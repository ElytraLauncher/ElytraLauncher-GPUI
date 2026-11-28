//! 系统文件对话框：Windows 使用 IFileOpenDialog，macOS/Linux 使用 rfd 的桌面后端。

use std::path::PathBuf;

fn open_dialog(pick_folders: bool, filter: Option<(&str, &[&str])>) -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        use windows::Win32::System::Com::{
            CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
            CoTaskMemFree, CoUninitialize,
        };
        use windows::Win32::UI::Shell::{
            Common::COMDLG_FILTERSPEC, FOS_FORCEFILESYSTEM, FOS_PICKFOLDERS, FileOpenDialog,
            IFileOpenDialog, SIGDN_FILESYSPATH,
        };
        use windows::core::{HSTRING, PCWSTR};
        unsafe {
            let hr = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let initialized = hr.is_ok();
            let picked = (|| -> Option<PathBuf> {
                let dialog: IFileOpenDialog =
                    CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?;
                let options = dialog.GetOptions().ok()?;
                let mut target = options | FOS_FORCEFILESYSTEM;
                if pick_folders {
                    target |= FOS_PICKFOLDERS;
                }
                dialog.SetOptions(target).ok()?;
                if !pick_folders && let Some((label, extensions)) = filter {
                    let spec = extensions
                        .iter()
                        .map(|extension| format!("*.{extension}"))
                        .collect::<Vec<_>>()
                        .join(";");
                    let label = HSTRING::from(label);
                    let spec = HSTRING::from(spec);
                    dialog
                        .SetFileTypes(&[COMDLG_FILTERSPEC {
                            pszName: PCWSTR(label.as_ptr()),
                            pszSpec: PCWSTR(spec.as_ptr()),
                        }])
                        .ok()?;
                }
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
        let mut dialog = rfd::FileDialog::new();
        if !pick_folders && let Some((label, extensions)) = filter {
            dialog = dialog.add_filter(label, extensions);
        }
        if pick_folders {
            dialog.pick_folder()
        } else {
            dialog.pick_file()
        }
    }
}

pub fn pick_folder() -> Option<PathBuf> {
    open_dialog(true, None)
}

pub fn pick_file() -> Option<PathBuf> {
    open_dialog(false, None)
}

/// 选择整合包（.mrpack / .zip，格式由领域层嗅探）。
pub fn pick_modpack_file() -> Option<PathBuf> {
    let label = rust_i18n::t!("download.tabs.modpack").to_string();
    open_dialog(false, Some((&label, &["mrpack", "zip"])))
}

/// 保存文件对话框（默认文件名 + png 扩展名）。
pub fn save_file(default_name: &str) -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        use windows::Win32::System::Com::{
            CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
            CoTaskMemFree, CoUninitialize,
        };
        use windows::Win32::UI::Shell::{
            FOS_FORCEFILESYSTEM, FOS_OVERWRITEPROMPT, FileSaveDialog, IFileSaveDialog,
            SIGDN_FILESYSPATH,
        };
        use windows::core::HSTRING;
        unsafe {
            let hr = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let initialized = hr.is_ok();
            let picked = (|| -> Option<PathBuf> {
                let dialog: IFileSaveDialog =
                    CoCreateInstance(&FileSaveDialog, None, CLSCTX_INPROC_SERVER).ok()?;
                let options = dialog.GetOptions().ok()?;
                dialog
                    .SetOptions(options | FOS_FORCEFILESYSTEM | FOS_OVERWRITEPROMPT)
                    .ok()?;
                let name = HSTRING::from(default_name);
                dialog.SetFileName(&name).ok()?;
                dialog.SetDefaultExtension(&HSTRING::from("png")).ok()?;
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
        rfd::FileDialog::new()
            .set_file_name(default_name)
            .add_filter("PNG", &["png"])
            .save_file()
    }
}
