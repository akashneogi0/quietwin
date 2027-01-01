use crate::guardrails::is_protected_process;
use crate::models::BackgroundApp;
use anyhow::Result;

pub struct KillSummary {
    pub terminated_pids: Vec<u32>,
    pub skipped_pids: Vec<u32>,
}

/// Forcefully shuts down every process in the target app group.
/// Refuses to touch any process matched by the Windows Core guardrail list.
pub fn force_kill_app(app: &BackgroundApp) -> Result<KillSummary> {
    let mut terminated_pids = Vec::new();
    let mut skipped_pids = Vec::new();

    for proc_entry in &app.processes {
        if is_protected_process(&proc_entry.name, &proc_entry.exe_path) {
            skipped_pids.push(proc_entry.pid);
            continue;
        }

        if terminate_pid(proc_entry.pid) {
            terminated_pids.push(proc_entry.pid);
        } else {
            skipped_pids.push(proc_entry.pid);
        }
    }

    Ok(KillSummary {
        terminated_pids,
        skipped_pids,
    })
}

#[cfg(windows)]
fn terminate_pid(pid: u32) -> bool {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{OpenProcess, TerminateProcess, PROCESS_TERMINATE};

    unsafe {
        let handle = OpenProcess(PROCESS_TERMINATE, 0, pid);
        if handle.is_null() {
            return false;
        }
        let ok = TerminateProcess(handle, 1) != 0;
        CloseHandle(handle);
        ok
    }
}

#[cfg(not(windows))]
fn terminate_pid(_pid: u32) -> bool {
    false
}
