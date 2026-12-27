// Windows' side of platform/dialog.rs: a task dialog, as MessageBox has no
// buttons of one's own.

use windows::Win32::Foundation::HWND;
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows::Win32::UI::Controls::{
    TASKDIALOG_BUTTON, TASKDIALOGCONFIG, TASKDIALOGCONFIG_0, TD_WARNING_ICON,
    TDF_ALLOW_DIALOG_CANCELLATION,
};
use windows::Win32::UI::WindowsAndMessaging::IDCANCEL;
use windows::core::{BOOL, HRESULT, HSTRING, PCWSTR, s, w};

pub const QUIT_BUTTON: &str = crate::app::strings::recovery::buttons::EXIT;

// The first button's ID, past those of the system's own, such as IDCANCEL.
const FIRST_ID: i32 = 100;

type TaskDialogIndirect =
    unsafe extern "system" fn(*const TASKDIALOGCONFIG, *mut i32, *mut i32, *mut BOOL) -> HRESULT;

// Looked up as it is needed: only version 6 of the library has it, which a
// program without a manifest that asks for it, such as the tests, does not
// get, and then would not start.
fn task_dialog() -> Option<TaskDialogIndirect> {
    // SAFETY: the name is one of the system's libraries, whose load runs no
    // code of anyone else's.
    let library = unsafe { LoadLibraryW(w!("comctl32.dll")) }.ok()?;
    // SAFETY: the library is never let go, and the type is the function's, as
    // commctrl.h declares it.
    unsafe {
        let found = GetProcAddress(library, s!("TaskDialogIndirect"))?;
        Some(std::mem::transmute::<
            unsafe extern "system" fn() -> isize,
            TaskDialogIndirect,
        >(found))
    }
}

pub fn ask(title: &str, body: &str, buttons: &[&str]) -> Option<usize> {
    let show = task_dialog()?;
    let (title, body) = (HSTRING::from(title), HSTRING::from(body));
    let labels: Vec<HSTRING> = buttons.iter().map(|label| HSTRING::from(*label)).collect();
    let buttons: Vec<TASKDIALOG_BUTTON> = labels
        .iter()
        .zip(FIRST_ID..)
        .map(|(label, id)| TASKDIALOG_BUTTON {
            nButtonID: id,
            pszButtonText: PCWSTR(label.as_ptr()),
        })
        .collect();
    let config = TASKDIALOGCONFIG {
        cbSize: size_of::<TASKDIALOGCONFIG>() as u32,
        hwndParent: HWND::default(),
        dwFlags: TDF_ALLOW_DIALOG_CANCELLATION,
        pszWindowTitle: w!("Wren"),
        Anonymous1: TASKDIALOGCONFIG_0 {
            pszMainIcon: TD_WARNING_ICON,
        },
        pszMainInstruction: PCWSTR(title.as_ptr()),
        pszContent: PCWSTR(body.as_ptr()),
        cButtons: buttons.len() as u32,
        pButtons: buttons.as_ptr(),
        nDefaultButton: FIRST_ID,
        ..Default::default()
    };
    let mut chosen = 0;
    // SAFETY: `config` and all it points to, `labels` and `buttons` among it,
    // last until the dialog closes, which is when this returns.
    let shown = unsafe {
        show(
            &config,
            &mut chosen,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        )
    };
    if shown.is_err() {
        return None;
    }
    // Escape, and the dialog's close button.
    if chosen == IDCANCEL.0 {
        return buttons.len().checked_sub(1);
    }
    usize::try_from(chosen - FIRST_ID)
        .ok()
        .filter(|index| *index < buttons.len())
}
