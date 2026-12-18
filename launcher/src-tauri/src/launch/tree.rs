//! Ends a program together with everything it started.
//!
//! Windows uses a job object, which also holds processes whose parent already quit. Unix kills the
//! process group and the groups of every descendant, because Horizon's launcher starts its own.

use tokio::process::{Child, Command};

pub struct Tree {
    #[cfg(windows)]
    job: Option<std::os::windows::io::OwnedHandle>,
    #[cfg(unix)]
    leader: Option<u32>,
    /// Kill when dropped. Never set for a game, which outlives a closed launcher.
    pub kill_on_drop: bool,
}

/// Must run before the program is spawned.
pub fn configure(command: &mut Command) {
    #[cfg(unix)]
    command.process_group(0);
    #[cfg(windows)]
    command.creation_flags(super::process::CREATE_NO_WINDOW);
}

#[cfg(windows)]
impl Tree {
    /// shortcut: a program that starts another before this call escapes the job; start it
    /// suspended if that ever happens.
    pub fn of(child: &Child, kill_on_drop: bool) -> Self {
        use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
        use windows_sys::Win32::System::JobObjects::{AssignProcessToJobObject, CreateJobObjectW};

        // SAFETY: null arguments ask for an unnamed job; a non-null result is a handle we own.
        let job = unsafe {
            let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
            (!job.is_null()).then(|| OwnedHandle::from_raw_handle(job))
        };
        let job = job.filter(|job| {
            // SAFETY: both handles are open for the duration of the call.
            child.raw_handle().is_some_and(|process| unsafe {
                AssignProcessToJobObject(job.as_raw_handle(), process) != 0
            })
        });
        Self { job, kill_on_drop }
    }

    pub fn kill(&self) {
        use std::os::windows::io::AsRawHandle;
        use windows_sys::Win32::System::JobObjects::TerminateJobObject;

        if let Some(job) = &self.job {
            // SAFETY: the handle is open as long as `self`.
            unsafe { TerminateJobObject(job.as_raw_handle(), 1) };
        }
    }
}

#[cfg(unix)]
impl Tree {
    pub fn of(child: &Child, kill_on_drop: bool) -> Self {
        Self {
            leader: child.id(),
            kill_on_drop,
        }
    }

    pub fn kill(&self) {
        let Some(leader) = self.leader else { return };
        let system = sysinfo::System::new_all();
        let mut family = vec![sysinfo::Pid::from_u32(leader)];
        let mut next = 0;
        while let Some(&parent) = family.get(next) {
            let children = system.processes().iter();
            family.extend(
                children
                    .filter(|(_, process)| process.parent() == Some(parent))
                    .map(|(pid, _)| *pid),
            );
            next += 1;
        }
        // A negative number means the whole group.
        let targets = family
            .iter()
            .flat_map(|pid| [format!("-{pid}"), pid.to_string()]);
        // Fails for targets that are already gone, which is fine.
        let _ = std::process::Command::new("kill")
            .args(["-KILL", "--"])
            .args(targets)
            .stderr(std::process::Stdio::null())
            .status();
    }
}

impl Drop for Tree {
    fn drop(&mut self) {
        if self.kill_on_drop {
            self.kill();
        }
    }
}
