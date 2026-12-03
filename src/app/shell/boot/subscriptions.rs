use crate::app::settings::download;
use crate::app::*;
use crate::platform::window_state;

impl Shell {
    /// 挂载输入框、滑杆和账号状态订阅。构造完成后调用。
    pub(super) fn wire_subscriptions(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let mut subs = std::mem::take(&mut self._subs);
        for input in self.tools.command_inputs.values() {
            subs.push(
                cx.subscribe_in(input, window, |_, _, event: &InputEvent, _, cx| {
                    if matches!(event, InputEvent::Change) {
                        cx.notify();
                    }
                }),
            );
        }
        for area in self.tools.command_areas.values() {
            subs.push(
                cx.subscribe_in(area, window, |_, _, event: &InputEvent, _, cx| {
                    if matches!(event, InputEvent::Change) {
                        cx.notify();
                    }
                }),
            );
        }
        for (key, input) in &self.tools.command_target_inputs {
            let model_key = key
                .rsplit_once(':')
                .map(|(head, _)| head.to_string())
                .unwrap_or_else(|| key.clone());
            subs.push(
                cx.subscribe_in(input, window, move |this, _, event: &InputEvent, _, cx| {
                    if matches!(event, InputEvent::Change) {
                        this.sync_command_target(&model_key, cx);
                    }
                }),
            );
        }
        for (key, area) in &self.tools.command_target_areas {
            let model_key = key.clone();
            subs.push(
                cx.subscribe_in(area, window, move |this, _, event: &InputEvent, _, cx| {
                    if matches!(event, InputEvent::Change) {
                        this.sync_command_target(&model_key, cx);
                    }
                }),
            );
        }
        for input in [
            &self.tools.entity_query,
            &self.tools.entity_name,
            &self.tools.entity_health,
            &self.tools.entity_level,
            &self.tools.entity_buy,
            &self.tools.entity_buy_count,
            &self.tools.entity_buy_b,
            &self.tools.entity_buy_b_count,
            &self.tools.entity_sell,
            &self.tools.entity_sell_count,
            &self.tools.entity_max_uses,
        ] {
            subs.push(
                cx.subscribe_in(input, window, |_, _, event: &InputEvent, _, cx| {
                    if matches!(event, InputEvent::Change) {
                        cx.notify();
                    }
                }),
            );
        }
        subs.push(cx.subscribe_in(
            &self.tools.entity_extra,
            window,
            |_, _, event: &InputEvent, _, cx| {
                if matches!(event, InputEvent::Change) {
                    cx.notify();
                }
            },
        ));
        for input in [
            &self.tools.give_item_query,
            &self.tools.give_name,
            &self.tools.give_hex,
            &self.tools.give_enchant_level,
            &self.tools.give_attribute_amount,
        ] {
            subs.push(
                cx.subscribe_in(input, window, |_, _, event: &InputEvent, _, cx| {
                    if matches!(event, InputEvent::Change) {
                        cx.notify();
                    }
                }),
            );
        }
        for area in [
            &self.tools.give_lore,
            &self.tools.give_raw_modern,
            &self.tools.give_raw_legacy,
        ] {
            subs.push(
                cx.subscribe_in(area, window, |_, _, event: &InputEvent, _, cx| {
                    if matches!(event, InputEvent::Change) {
                        cx.notify();
                    }
                }),
            );
        }
        subs.push(cx.subscribe_in(
            &self.maps.world.player_search,
            window,
            |_, _, event: &InputEvent, _, cx| {
                if matches!(event, InputEvent::Change) {
                    cx.notify();
                }
            },
        ));
        subs.push(cx.subscribe_in(
            &self.download.cf_key_input,
            window,
            |_, _, event: &InputEvent, _, cx| {
                if matches!(event, InputEvent::Change) {
                    cx.notify();
                }
            },
        ));
        subs.push(cx.subscribe_in(
            &self.instance.detail_search,
            window,
            |_, _, event: &InputEvent, _, cx| {
                if matches!(event, InputEvent::Change) {
                    cx.notify();
                }
            },
        ));
        subs.push(cx.subscribe_in(
            &self.instance.search,
            window,
            |_, _, event: &InputEvent, _, cx| {
                if matches!(event, InputEvent::Change) {
                    cx.notify();
                }
            },
        ));
        subs.push(cx.subscribe_in(
            &self.instance.server_input,
            window,
            |this, _, event: &InputEvent, _, cx| {
                if matches!(event, InputEvent::Change)
                    && this.active == Nav::InstanceManage
                    && this.instance.detail_tab == DetailTab::Server
                    && let Some(version_id) = this.current_version_id()
                {
                    this.schedule_instance_server_save(&version_id, cx);
                }
            },
        ));
        subs.push(cx.subscribe_in(
            &self.instance.port_input,
            window,
            |this, _, event: &InputEvent, _, cx| {
                if matches!(event, InputEvent::Change)
                    && this.active == Nav::InstanceManage
                    && this.instance.detail_tab == DetailTab::Server
                    && let Some(version_id) = this.current_version_id()
                {
                    this.schedule_instance_server_save(&version_id, cx);
                }
            },
        ));
        {
            let (input, _) = (&self.launch.title_input, ());
            subs.push(
                cx.subscribe_in(input, window, |this, _, event: &InputEvent, _, cx| {
                    if matches!(event, InputEvent::Change) {
                        this.sync_launch_inputs(cx);
                    }
                }),
            );
        }
        for input in [
            &self.instance.launch_title_input,
            &self.instance.launch_width_input,
            &self.instance.launch_height_input,
        ] {
            subs.push(
                cx.subscribe_in(input, window, |this, _, event: &InputEvent, _, cx| {
                    if matches!(event, InputEvent::Change)
                        && this.active == Nav::InstanceManage
                        && this.instance.detail_tab == DetailTab::LaunchOptions
                        && this.instance.launch_draft.is_some()
                    {
                        this.schedule_instance_launch_save(cx);
                    }
                }),
            );
        }
        subs.push(cx.subscribe_in(
            &self.instance.jvm_arg_input,
            window,
            |this, _, event: &InputEvent, window, cx| {
                if matches!(event, InputEvent::PressEnter { .. })
                    && this.active == Nav::InstanceManage
                    && this.instance.detail_tab == DetailTab::LaunchOptions
                {
                    this.add_instance_jvm_arg(window, cx);
                }
            },
        ));
        subs.push(cx.subscribe_in(
            &self.instance.game_arg_input,
            window,
            |this, _, event: &InputEvent, window, cx| {
                if matches!(event, InputEvent::PressEnter { .. })
                    && this.active == Nav::InstanceManage
                    && this.instance.detail_tab == DetailTab::LaunchOptions
                {
                    this.add_instance_game_arg(window, cx);
                }
            },
        ));
        subs.push(cx.subscribe_in(
            &self.launch.jvm_args_input,
            window,
            |this, _, event: &InputEvent, window, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.add_jvm_arg(window, cx);
                }
            },
        ));
        subs.push(cx.subscribe(
            &self.launch.mem_slider,
            |this, _state, event: &SliderEvent, cx| {
                if let SliderEvent::Change(value) = event {
                    let start = ((value.start().round() as u32) / 256) * 256;
                    let end = ((value.end().round() as u32) / 256) * 256;
                    this.settings.launch.min_mem = Some(start.max(256));
                    this.settings.launch.mem_mb = end.max(start + 256);
                    this.settings.launch.mem_mode = "Custom".into();
                    this.settings.save();
                    cx.notify();
                }
            },
        ));
        subs.push(cx.subscribe(
            &self.download.threads_slider,
            |this, _state, event: &SliderEvent, cx| {
                if let SliderEvent::Change(value) = event {
                    this.settings.download.concurrency = value.end().round() as u32;
                    this.settings.save();
                    download::sync(&this.game_dir);
                    cx.notify();
                }
            },
        ));
        subs.push(cx.subscribe(
            &self.skin.alpha_slider,
            |this, _state, event: &SliderEvent, cx| {
                if let SliderEvent::Change(value) = event {
                    this.skin.alpha = value.end().round().clamp(0.0, 255.0) as u8;
                    cx.notify();
                }
            },
        ));
        subs.push(cx.subscribe(
            &self.download.speed_slider,
            |this, _state, event: &SliderEvent, cx| {
                if let SliderEvent::Change(value) = event {
                    this.settings.download.max_speed_kb = (value.end().round() as u32 / 256) * 256;
                    this.settings.save();
                    download::sync(&this.game_dir);
                    cx.notify();
                }
            },
        ));
        subs.push(cx.subscribe_in(
            &self.tools.motd_input,
            window,
            |this, state, event: &InputEvent, _, cx| {
                if matches!(event, InputEvent::Change) {
                    this.tools.motd_text = state.read(cx).value().to_string();
                    cx.notify();
                }
            },
        ));
        subs.push(cx.subscribe_in(
            &self.tools.tool_status_input,
            window,
            |this, _, event: &InputEvent, _, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.check_server_status(cx);
                }
            },
        ));
        subs.push(cx.subscribe_in(
            &self.launch.game_args_input,
            window,
            |this, _, event: &InputEvent, window, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.add_game_arg(window, cx);
                }
            },
        ));
        subs.push(cx.subscribe_in(
            &self.launch.width_input,
            window,
            |this, _, event: &InputEvent, _, cx| {
                if matches!(event, InputEvent::Change) {
                    this.sync_launch_inputs(cx);
                }
            },
        ));
        subs.push(cx.subscribe_in(
            &self.launch.height_input,
            window,
            |this, _, event: &InputEvent, _, cx| {
                if matches!(event, InputEvent::Change) {
                    this.sync_launch_inputs(cx);
                }
            },
        ));
        subs.push(cx.subscribe_in(
            &self.accounts.offline_input,
            window,
            |this, _, event: &InputEvent, _, cx| {
                match event {
                    InputEvent::Focus => {
                        this.accounts.offline_focused = true;
                        this.accounts.offline_focus_key += 1;
                    }
                    InputEvent::Blur => {
                        this.accounts.offline_focused = false;
                        this.accounts.offline_focus_key += 1;
                    }
                    InputEvent::Change => {
                        this.schedule_offline_avatar(cx);
                        this.schedule_offline_save(cx);
                        return;
                    }
                    _ => return,
                }
                cx.notify();
            },
        ));
        let category_inputs: Vec<_> = DownloadTab::community()
            .into_iter()
            .filter_map(|tab| {
                self.community_state(tab)
                    .map(|state| (tab, state.input.clone()))
            })
            .collect();
        for (tab, input) in category_inputs {
            subs.push(cx.subscribe_in(
                &input,
                window,
                move |this, _, event: &InputEvent, _, cx| {
                    if matches!(event, InputEvent::PressEnter { .. }) {
                        if let Some(state) = this
                            .community
                            .searches
                            .get_mut(tab.community_index().unwrap_or(0))
                        {
                            state.page = 1;
                        }
                        this.search_community_category(tab, cx);
                    }
                },
            ));
        }
        subs.push(cx.on_app_quit(|_, cx| {
            if let Some(window) = cx.active_window() {
                let _ = window.update(cx, |_, window, _| {
                    window_state::save(window.window_bounds());
                });
            }
            async {}
        }));
        self._subs = subs;
    }
}
