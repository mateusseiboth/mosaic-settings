//! Trocar o PIN, que é a senha do usuário. Sem privilégios só o `passwd`
//! (setuid) grava a senha nova, e ele só conversa com um terminal: roda num
//! pseudo-terminal e as perguntas dele são respondidas daqui, como faz o
//! GNOME. Com LC_ALL=C as perguntas vêm sempre em inglês.

use std::io::{Read, Write};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// O que fazer com o que o passwd escreveu até agora.
#[derive(Debug, Clone, PartialEq)]
pub enum Step {
    /// Esperar mais saída.
    Wait,
    /// Mandar o PIN atual.
    SendCurrent,
    /// Mandar o PIN novo (também quando ele pede para repetir).
    SendNew,
    Done,
    Failed(PinError),
}

#[derive(Debug, Clone, PartialEq)]
pub enum PinError {
    /// O PIN atual não confere.
    WrongCurrent,
    /// O sistema recusou o PIN novo (curto ou simples demais).
    Rejected,
    /// O passwd não rodou ou parou sem dizer por quê.
    Unavailable,
}

impl PinError {
    pub fn message(&self) -> &'static str {
        match self {
            PinError::WrongCurrent => "O PIN atual está incorreto. Tente novamente.",
            PinError::Rejected => "Este PIN não pode ser usado. Escolha um PIN mais longo.",
            PinError::Unavailable => "Não foi possível alterar o PIN. Tente novamente.",
        }
    }
}

/// Decide a resposta pela última linha (a pergunta em aberto) e pelo que o
/// passwd já disse. `asked` conta as perguntas já respondidas.
pub fn next_step(output: &str, asked: usize) -> Step {
    let lower = output.to_lowercase();
    let failed = [
        ("authentication token manipulation error", PinError::WrongCurrent),
        ("authentication failure", PinError::WrongCurrent),
        ("bad password", PinError::Rejected),
        ("have exhausted maximum number of retries", PinError::Rejected),
        ("passwords do not match", PinError::Rejected),
    ];
    if let Some((_, error)) = failed.iter().find(|(text, _)| lower.contains(text)) {
        return Step::Failed(error.clone());
    }
    if lower.contains("updated successfully") || lower.contains("all authentication tokens updated") {
        return Step::Done;
    }
    let pending = lower.lines().last().unwrap_or("").trim_end();
    if !pending.ends_with(':') {
        return Step::Wait;
    }
    let asking_new = pending.contains("new") || pending.contains("retype");
    match (asking_new, asked) {
        (false, 0) => Step::SendCurrent,
        (true, _) => Step::SendNew,
        _ => Step::Wait,
    }
}

fn open_pty() -> std::io::Result<(OwnedFd, OwnedFd)> {
    let mut master = 0;
    let mut slave = 0;
    // SAFETY: openpty fills the two descriptors; the null pointers ask for
    // no name, termios or window size.
    let r = unsafe { libc::openpty(&mut master, &mut slave, std::ptr::null_mut(), std::ptr::null(), std::ptr::null()) };
    if r != 0 {
        return Err(std::io::Error::last_os_error());
    }
    // SAFETY: both were just opened and are owned here.
    Ok(unsafe { (OwnedFd::from_raw_fd(master), OwnedFd::from_raw_fd(slave)) })
}

/// Troca o PIN rodando `program` (o passwd) num pseudo-terminal.
pub fn change_pin_with(program: &str, current: &str, new: &str) -> Result<(), PinError> {
    let (master, slave) = open_pty().map_err(|_| PinError::Unavailable)?;
    let slave_fd = slave.as_raw_fd();
    let mut command = Command::new(program);
    command
        .env("LC_ALL", "C")
        .stdin(Stdio::from(slave.try_clone().map_err(|_| PinError::Unavailable)?))
        .stdout(Stdio::from(slave.try_clone().map_err(|_| PinError::Unavailable)?))
        .stderr(Stdio::from(slave));
    // SAFETY: only async-signal-safe calls between fork and exec: a new
    // session with the pseudo-terminal as its controlling terminal.
    unsafe {
        command.pre_exec(move || {
            if libc::setsid() < 0 || libc::ioctl(slave_fd, libc::TIOCSCTTY, 0) < 0 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    let mut child = command.spawn().map_err(|_| PinError::Unavailable)?;
    drop(command);
    let result = converse(master, current, new);
    let _ = child.kill();
    let _ = child.wait();
    result
}

fn converse(master: OwnedFd, current: &str, new: &str) -> Result<(), PinError> {
    // SAFETY: the flag change only affects this descriptor.
    unsafe {
        let flags = libc::fcntl(master.as_raw_fd(), libc::F_GETFL);
        libc::fcntl(master.as_raw_fd(), libc::F_SETFL, flags | libc::O_NONBLOCK);
    }
    let mut pty = std::fs::File::from(master);
    let deadline = Instant::now() + Duration::from_secs(15);
    let mut output = String::new();
    let mut asked = 0;
    let mut buffer = [0u8; 512];
    while Instant::now() < deadline {
        match pty.read(&mut buffer) {
            Ok(0) => break,
            Ok(n) => output.push_str(&String::from_utf8_lossy(&buffer[..n])),
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => std::thread::sleep(Duration::from_millis(30)),
            // EIO: the program closed the terminal (it exited).
            Err(_) => break,
        }
        let answer = match next_step(&output, asked) {
            Step::Wait => continue,
            Step::Done => return Ok(()),
            Step::Failed(error) => return Err(error),
            Step::SendCurrent => current,
            Step::SendNew => new,
        };
        pty.write_all(format!("{answer}\n").as_bytes()).map_err(|_| PinError::Unavailable)?;
        asked += 1;
        // What was answered is no longer the open question.
        output.push('\n');
    }
    match next_step(&output, asked) {
        Step::Done => Ok(()),
        Step::Failed(error) => Err(error),
        _ => Err(PinError::Unavailable),
    }
}

pub fn change_pin(current: &str, new: &str) -> Result<(), PinError> {
    change_pin_with("passwd", current, new)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn answers_the_current_pin_first() {
        assert_eq!(next_step("Changing password for ana.\nCurrent password: ", 0), Step::SendCurrent);
    }

    #[test]
    fn answers_the_new_pin_twice() {
        assert_eq!(next_step("Current password: \nNew password: ", 1), Step::SendNew);
        assert_eq!(next_step("Current password: \nNew password: \nRetype new password: ", 2), Step::SendNew);
    }

    #[test]
    fn waits_for_a_whole_question() {
        assert_eq!(next_step("Changing password for ana.\n", 0), Step::Wait);
        assert_eq!(next_step("Current pass", 0), Step::Wait);
    }

    #[test]
    fn recognises_success_and_failures() {
        assert_eq!(next_step("passwd: password updated successfully\n", 3), Step::Done);
        assert_eq!(
            next_step("passwd: Authentication token manipulation error\n", 1),
            Step::Failed(PinError::WrongCurrent)
        );
        assert_eq!(
            next_step("BAD PASSWORD: The password is shorter than 8 characters\nNew password: ", 2),
            Step::Failed(PinError::Rejected)
        );
    }

    #[test]
    fn messages_say_what_to_do_without_dashes() {
        for e in [PinError::WrongCurrent, PinError::Rejected, PinError::Unavailable] {
            assert!(e.message().ends_with('.'));
            assert!(!e.message().contains('—'));
        }
    }

    /// A stand-in for passwd: same questions, on a terminal, checks the
    /// current PIN against "1234".
    fn fake_passwd(dir: &std::path::Path) -> String {
        let path = dir.join("fake-passwd");
        std::fs::write(
            &path,
            "#!/bin/sh\n\
             [ -t 0 ] || { echo 'passwd: not a terminal'; exit 1; }\n\
             stty -echo\n\
             printf 'Current password: '; read cur; echo\n\
             [ \"$cur\" = 1234 ] || { echo 'passwd: Authentication token manipulation error'; exit 1; }\n\
             printf 'New password: '; read a; echo\n\
             printf 'Retype new password: '; read b; echo\n\
             [ \"$a\" = \"$b\" ] || { echo 'Sorry, passwords do not match.'; exit 1; }\n\
             echo \"$a\" > \"$(dirname \"$0\")/saved\"\n\
             echo 'passwd: password updated successfully'\n",
        )
        .unwrap();
        std::fs::set_permissions(&path, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
        path.display().to_string()
    }

    fn scratch(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("mosaic-pin-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn changes_the_pin_through_a_terminal() {
        let dir = scratch("ok");
        assert_eq!(change_pin_with(&fake_passwd(&dir), "1234", "5678"), Ok(()));
        assert_eq!(std::fs::read_to_string(dir.join("saved")).unwrap().trim(), "5678");
    }

    #[test]
    fn a_wrong_current_pin_is_reported() {
        let dir = scratch("wrong");
        assert_eq!(change_pin_with(&fake_passwd(&dir), "0000", "5678"), Err(PinError::WrongCurrent));
        assert!(!dir.join("saved").exists());
    }

    #[test]
    fn a_missing_program_is_unavailable() {
        assert_eq!(change_pin_with("/nonexistent/passwd", "1", "2"), Err(PinError::Unavailable));
    }
}
