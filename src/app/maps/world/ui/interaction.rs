use super::*;

impl Shell {
    pub(crate) fn worldmap_hover(&mut self, block: Option<(i32, i32)>, cx: &mut Context<Self>) {
        let state = &mut self.maps.world;
        let Some(root) = state.root_path() else {
            return;
        };
        let Some((x, z)) = block else {
            if state.hover.is_some() {
                state.hover = None;
                state.hover_gen = state.hover_gen.wrapping_add(1);
                cx.notify();
            }
            return;
        };
        if state
            .hover
            .as_ref()
            .is_some_and(|hover| hover.x == x && hover.z == z)
        {
            return;
        }
        let dimension = state.dimension.clone();
        let max_y = state.max_y;
        state.hover = Some(WorldHover {
            x,
            z,
            biome: None,
            pending: true,
        });
        state.hover_gen = state.hover_gen.wrapping_add(1);
        let generation = state.hover_gen;
        let tx = state.event_tx.clone();
        cx.notify();
        elytra_domain::util::spawn(async move {
            tokio::time::sleep(Duration::from_millis(120)).await;
            let result = tokio::task::spawn_blocking(move || {
                let file = region_file_for(&root, &dimension, x, z);
                surface_info(&file, x, z, max_y.clamp(-512, 512) as isize)
                    .and_then(|(_, biome, _)| biome)
            })
            .await;
            let biome = result.unwrap_or_default();
            let _ = tx.send(WorldEvent::Hover {
                generation,
                x,
                z,
                biome,
            });
        });
    }

    pub(crate) fn worldmap_copy_seed(&mut self, cx: &mut Context<Self>) {
        let Some(seed) = self.maps.world.seed.clone() else {
            self.show_toast(t!("worldPreview.seedMissing").to_string(), cx);
            return;
        };
        cx.write_to_clipboard(ClipboardItem::new_string(seed));
        self.show_toast(t!("worldPreview.seedCopied").to_string(), cx);
    }

    pub(crate) fn worldmap_open_folder(&mut self, cx: &mut Context<Self>) {
        let Some(root) = self.maps.world.root_path() else {
            return;
        };
        cx.open_with_system(&root);
    }

    pub(crate) fn worldmap_reset_view(&mut self, cx: &mut Context<Self>) {
        let state = &mut self.maps.world;
        let pairs: Vec<(i32, i32)> = state
            .regions
            .iter()
            .map(|region| (region.x, region.z))
            .collect();
        if let Some(fit) = MapFit::from_regions(&pairs) {
            state.view.request_fit(fit);
            cx.notify();
        }
    }

    pub(crate) fn worldmap_open_root(&mut self, root: std::path::PathBuf, cx: &mut Context<Self>) {
        match discover_worlds(&root) {
            Ok(entries) if !entries.is_empty() => {
                self.maps.world.roots = entries;
                self.maps.world.selected = Some(0);
                self.active = crate::app::Nav::Tools;
                self.tools.tab = WORLD_MAP_TAB;
                self.worldmap_open_selected(cx);
            }
            Ok(_) => self.show_toast(t!("tools.worldpreview.noWorlds").to_string(), cx),
            Err(error) => self.show_toast(format_error_text(&error.to_string()), cx),
        }
    }

    pub(crate) fn worldmap_toggle_dim_panel(&mut self, cx: &mut Context<Self>) {
        self.maps.world.dim_open = !self.maps.world.dim_open;
        if !self.maps.world.dim_open {
            self.maps.world.dims_more = false;
        }
        cx.notify();
    }

    pub(crate) fn worldmap_toggle_extra_dimensions(&mut self, cx: &mut Context<Self>) {
        self.maps.world.dims_more = !self.maps.world.dims_more;
        cx.notify();
    }

    pub(crate) fn worldmap_toggle_config(&mut self, cx: &mut Context<Self>) {
        self.maps.world.config_open = !self.maps.world.config_open;
        cx.notify();
    }

    pub(crate) fn worldmap_toggle_players(&mut self, cx: &mut Context<Self>) {
        self.maps.world.player_open = !self.maps.world.player_open;
        cx.notify();
    }

    pub(crate) fn worldmap_toggle_find(&mut self, cx: &mut Context<Self>) {
        let open = !self.maps.world.find_open;
        self.maps.world.find_open = open;
        if open && self.maps.world.find_mode == 0 {
            self.worldmap_ensure_biomes(cx);
        }
        cx.notify();
    }

    pub(crate) fn worldmap_toggle_coord(&mut self, cx: &mut Context<Self>) {
        self.maps.world.coord_open = !self.maps.world.coord_open;
        cx.notify();
    }

    pub(crate) fn worldmap_clear(&mut self, cx: &mut Context<Self>) {
        let state = &mut self.maps.world;
        state.roots.clear();
        state.selected = None;
        state.info = None;
        state.dimension.clear();
        state.regions.clear();
        state.seed = None;
        state.players.clear();
        state.selected_players.clear();
        state.players_loading = false;
        state.player_selection_seeded = false;
        state.player_gen = state.player_gen.wrapping_add(1);
        state.biomes.clear();
        state.biome_index = None;
        state.biomes_loading = false;
        state.find_busy = false;
        state.find_status = None;
        state.show_slime = false;
        state.find_after_scan = false;
        state.find_hit = None;
        state.hover = None;
        state.error = None;
        for image in state.view.reset() {
            cx.drop_image(image, None);
        }
        self.maps.reset_world_caches();
        cx.notify();
    }

    pub(crate) fn worldmap_copy_coords(&mut self, cx: &mut Context<Self>) {
        let Some(hover) = self.maps.world.hover.as_ref() else {
            return;
        };
        let text = format!("X: {}, Z: {}", hover.x, hover.z);
        cx.write_to_clipboard(ClipboardItem::new_string(text));
        self.show_toast(t!("common.action.copied").to_string(), cx);
    }
}
