//! 系统文件夹选择对话框：Windows 使用 IFileOpenDialog，macOS/Linux 使用 rfd 的桌面后端。

use std::path::PathBuf;

fn open_folder_dialog() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        use windows::Win32::System::Com::{
            CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
            CoTaskMemFree, CoUninitialize,
        };
        use windows::Win32::UI::Shell::{
            FOS_FORCEFILESYSTEM, FOS_PICKFOLDERS, FileOpenDialog, IFileOpenDialog,
            SIGDN_FILESYSPATH,
        };
        unsafe {
            let hr = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let initialized = hr.is_ok();
            let picked = (|| -> Option<PathBuf> {
                let dialog: IFileOpenDialog =
                    CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?;
                let options = dialog.GetOptions().ok()?;
                dialog
                    .SetOptions(options | FOS_FORCEFILESYSTEM | FOS_PICKFOLDERS)
                    .ok()?;
                dialog.Show(None).ok()?;
                let item = dialog.GetResult().ok()?;
                let wide = item.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
                let text = wide.to_string().ok()?;
                CoTaskMemFree(Some(wide.0 as *const core::ffi::c_void));
                Some(PathBuf::from(text))
            })();
            if initialized {
                CoUninitialize();
            }
            picked
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        rfd::FileDialog::new().pick_folder()
    }
}

pub fn pick_folder() -> Option<PathBuf> {
    open_folder_dialog()
}
