//! 任务中心步骤列表：固定业务顺序，最终 Loader 配置必须等本体/文件完成。

use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::*;

use crate::app::{InstallStep, Shell};
use crate::ui::theme::*;

/// 与 Tauri 任务页一致的固定业务顺序；未知步骤保持稳定排序。
fn step_rank(kind: Option<&str>) -> u8 {
    match kind {
        Some("version_json") => 0,
        Some("client_jar") => 1,
        Some("libraries") => 2,
        Some("assets") => 3,
        Some("natives") => 4,
        Some("loader_libs") => 5,
        Some("optifine") => 6,
        Some("fabric_api") => 7,
        Some("loader_config") => 8,
        Some("java_runtime") => 0,
        Some("repair_client") => 0,
        Some("repair_libraries") => 1,
        Some("repair_assets") => 2,
        Some("repair_natives") => 3,
        Some("modpack_download") => 0,
        Some("modpack_parse") => 1,
        Some("modpack_version_json") => 2,
        Some("modpack_game") => 3,
        Some("modpack_libraries") => 4,
        Some("modpack_assets") => 5,
        Some("modpack_natives") => 6,
        Some("modpack_loader_files") => 7,
        Some("modpack_loader_config") => 8,
        Some("export_scan") => 0,
        Some("export_pack") => 1,
        Some("file") => 20,
        Some("modpack_overrides") => 30,
        _ => 100,
    }
}

fn config_dependency_pending(steps: &[InstallStep], kind: &str) -> bool {
    let rank = step_rank(Some(kind));
    steps
        .iter()
        .any(|step| step_rank(step.kind.as_deref()) < rank && step.status != "done")
}

pub(crate) fn task_steps(shell: &Shell, steps: &[InstallStep]) -> AnyElement {
    let palette = shell.palette;
    // 领域层在 loader JSON 就绪时会先发 ConfigDone；启动器语义上的“最终配置”必须等
    // 同任务内所有更早步骤（含原版 client_jar/assets）完成，否则会把并行下载误报成已收尾。
    let config_pending = |kind: &str| config_dependency_pending(steps, kind);
    let mut ordered: Vec<_> = steps.iter().collect();
    ordered.sort_by_key(|step| step_rank(step.kind.as_deref()));
    let rows: Vec<AnyElement> = ordered
        .into_iter()
        .map(|step| {
            let normalized = step.status != "error"
                && match step.kind.as_deref() {
                    Some(kind @ ("loader_config" | "modpack_loader_config")) => {
                        config_pending(kind)
                    }
                    _ => false,
                };
            let status = if normalized {
                "pending"
            } else {
                step.status.as_str()
            };
            let step_progress = if normalized { 0.0 } else { step.progress };
            let color = match status {
                "done" => palette.success,
                "running" => palette.brand,
                "error" => palette.danger,
                _ => palette.text_tertiary,
            };
            div()
                .flex()
                .items_center()
                .gap(px(spacing::N8))
                .child(
                    div()
                        .size(px(6.))
                        .flex_none()
                        .rounded(px(radius::FULL))
                        .bg(rgba(color)),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .truncate()
                        .text_size(px(font::XS))
                        .text_color(rgba(if status == "pending" {
                            palette.text_tertiary
                        } else {
                            palette.text_secondary
                        }))
                        .child(step.name.clone()),
                )
                .children((status == "running").then(|| {
                    div()
                        .w(px(64.))
                        .h(px(3.))
                        .flex_none()
                        .rounded(px(radius::FULL))
                        .bg(rgba(palette.surface_hover))
                        .child(
                            div()
                                .h_full()
                                .w(relative(step_progress.clamp(0.0, 100.0) / 100.0))
                                .rounded(px(radius::FULL))
                                .bg(rgba(palette.brand)),
                        )
                }))
                .children((status != "pending").then(|| {
                    div()
                        .w(px(34.))
                        .text_right()
                        .text_size(px(font::XXS))
                        .text_color(rgba(palette.text_tertiary))
                        .child(format!("{}%", step_progress.floor() as u32))
                }))
                .into_any_element()
        })
        .collect();
    div()
        .flex()
        .flex_col()
        .gap(px(spacing::N4))
        .max_h(px(180.))
        .overflow_y_scrollbar()
        .p(px(spacing::N8))
        .rounded(px(radius::SM))
        .bg(rgba(palette.surface_page))
        .children(rows)
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::config_dependency_pending;
    use crate::app::InstallStep;

    fn step(kind: &str, status: &str) -> InstallStep {
        InstallStep {
            name: kind.to_string(),
            kind: Some(kind.to_string()),
            status: status.to_string(),
            progress: 0.0,
        }
    }

    #[test]
    fn final_config_waits_for_vanilla_client_even_if_config_done_first() {
        let steps = [
            step("version_json", "done"),
            step("client_jar", "running"),
            step("loader_libs", "done"),
            step("loader_config", "done"),
        ];
        assert!(config_dependency_pending(&steps, "loader_config"));

        let finished = [
            step("version_json", "done"),
            step("client_jar", "done"),
            step("loader_libs", "done"),
            step("loader_config", "done"),
        ];
        assert!(!config_dependency_pending(&finished, "loader_config"));
    }
}
