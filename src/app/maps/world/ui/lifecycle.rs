use super::*;

impl Shell {
    pub(crate) fn install_worldmap_consumers(&mut self, cx: &mut Context<Self>) {
        if let Some(tile_rx) = self.maps.world.tile_rx.take() {
            cx.spawn(async move |this, cx| {
                loop {
                    cx.background_executor()
                        .timer(Duration::from_millis(16))
                        .await;
                    let mut batch = Vec::new();
                    while let Ok(outcome) = tile_rx.try_recv() {
                        batch.push(outcome);
                    }
                    if batch.is_empty() {
                        continue;
                    }
                    this.update(cx, |this, cx| {
                        let (changed, removed) = this.maps.world.view.apply_outcomes(batch);
                        for image in removed {
                            cx.drop_image(image, None);
                        }
                        if changed {
                            cx.notify();
                        }
                    })
                    .ok();
                }
            })
            .detach();
        }
        if let Some(event_rx) = self.maps.world.event_rx.take() {
            cx.spawn(async move |this, cx| {
                loop {
                    cx.background_executor()
                        .timer(Duration::from_millis(60))
                        .await;
                    let mut events = Vec::new();
                    while let Ok(event) = event_rx.try_recv() {
                        events.push(event);
                    }
                    if events.is_empty() {
                        continue;
                    }
                    this.update(cx, |this, cx| {
                        let mut changed = false;
                        let mut open_first = false;
                        let mut focus_player = None;
                        let mut switch_dimension = false;
                        let mut run_find = false;
                        for event in events {
                            match event {
                                WorldEvent::Roots { entries, error } => {
                                    changed = true;
                                    let state = &mut this.maps.world;
                                    state.error = error;
                                    if state.error.is_none() {
                                        state.roots = entries;
                                        state.selected = (!state.roots.is_empty()).then_some(0);
                                        open_first = state.selected.is_some();
                                    }
                                }
                                WorldEvent::Hover {
                                    generation,
                                    x,
                                    z,
                                    biome,
                                } => {
                                    let state = &mut this.maps.world;
                                    if generation != state.hover_gen {
                                        continue;
                                    }
                                    if let Some(hover) = state.hover.as_mut()
                                        && hover.x == x
                                        && hover.z == z
                                    {
                                        hover.biome = biome;
                                        hover.pending = false;
                                        changed = true;
                                    }
                                }
                                WorldEvent::Biomes {
                                    generation,
                                    biomes,
                                    error,
                                } => {
                                    let state = &mut this.maps.world;
                                    if generation != state.biome_gen {
                                        continue;
                                    }
                                    state.biomes_loading = false;
                                    changed = true;
                                    let after_scan = state.find_after_scan;
                                    state.find_after_scan = false;
                                    match error {
                                        Some(error) => state.find_status = Some(error),
                                        None => {
                                            state.biomes = biomes;
                                            state.biome_index =
                                                (!state.biomes.is_empty()).then_some(0);
                                            state.find_status = if state.biomes.is_empty() {
                                                Some(t!("worldPreview.noBiomes").to_string())
                                            } else {
                                                None
                                            };
                                            run_find = after_scan && !state.biomes.is_empty();
                                        }
                                    }
                                }
                                WorldEvent::Find {
                                    generation,
                                    hit,
                                    status,
                                    error,
                                } => {
                                    let state = &mut this.maps.world;
                                    if generation != state.find_gen {
                                        continue;
                                    }
                                    state.find_busy = false;
                                    state.find_status = error.or(status);
                                    state.find_hit = hit;
                                    changed = true;
                                    if let Some((x, z)) = hit {
                                        state.view.set_camera(MapCamera {
                                            x: x as f32,
                                            z: z as f32,
                                            scale: state.view.camera().scale.max(0.5),
                                        });
                                    }
                                }
                                WorldEvent::Players {
                                    generation,
                                    players,
                                    focus,
                                } => {
                                    let state = &mut this.maps.world;
                                    if generation != state.player_gen {
                                        continue;
                                    }
                                    state.players_loading = false;
                                    let available: HashSet<String> =
                                        players.iter().map(|player| player.uuid.clone()).collect();
                                    state.players = players;
                                    if state.player_selection_seeded {
                                        state
                                            .selected_players
                                            .retain(|uuid| available.contains(uuid));
                                    } else {
                                        state.player_selection_seeded = true;
                                        state.selected_players = state
                                            .players
                                            .iter()
                                            .take(5)
                                            .map(|player| player.uuid.clone())
                                            .collect();
                                    }
                                    if focus && !state.players.is_empty() {
                                        let player = state.players[0].clone();
                                        let dimension_available =
                                            state.info.as_ref().is_some_and(|info| {
                                                info.dimensions.contains(&player.dimension)
                                            });
                                        if dimension_available {
                                            if state.dimension != player.dimension {
                                                state.dimension = player.dimension.clone();
                                                switch_dimension = true;
                                            }
                                            focus_player = Some((player.x as f32, player.z as f32));
                                        }
                                    }
                                    changed = true;
                                }
                            }
                        }
                        if switch_dimension {
                            this.worldmap_reload_regions(cx);
                        }
                        if let Some((x, z)) = focus_player {
                            this.maps.world.view.focus_on(x, z, 1.0);
                            cx.notify();
                        }
                        if run_find {
                            this.worldmap_find(cx);
                        }
                        if changed {
                            cx.notify();
                        }
                        if open_first {
                            this.worldmap_open_selected(cx);
                        }
                    })
                    .ok();
                }
            })
            .detach();
        }
    }

    pub(crate) fn worldmap_pick_folder(&mut self, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: None,
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = rx.await else {
                return;
            };
            let Some(folder) = paths.into_iter().next() else {
                return;
            };
            this.update(cx, |this, cx| this.worldmap_discover_folder(folder, cx))
                .ok();
        })
        .detach();
    }

    fn worldmap_discover_folder(&mut self, folder: std::path::PathBuf, cx: &mut Context<Self>) {
        let tx = self.maps.world.event_tx.clone();
        self.maps.world.loading = true;
        self.maps.world.error = None;
        cx.notify();
        elytra_domain::util::spawn(async move {
            let result = tokio::task::spawn_blocking(move || discover_worlds(&folder)).await;
            let (entries, error) = match result {
                Ok(Ok(entries)) => (entries, None),
                Ok(Err(error)) => (Vec::new(), Some(format_error_text(&error.to_string()))),
                Err(error) => (Vec::new(), Some(error.to_string())),
            };
            let _ = tx.send(WorldEvent::Roots { entries, error });
        });
    }

    pub(crate) fn worldmap_select_world(&mut self, index: usize, cx: &mut Context<Self>) {
        if self.maps.world.roots.get(index).is_none() {
            return;
        }
        self.maps.world.selected = Some(index);
        self.worldmap_open_selected(cx);
    }

    pub(crate) fn worldmap_refresh(&mut self, cx: &mut Context<Self>) {
        let Some(root) = self.maps.world.root_path() else {
            return;
        };
        let info = world_info(&root);
        let state = &mut self.maps.world;
        if !info.dimensions.contains(&state.dimension) {
            state.dimension = info.dimensions.first().cloned().unwrap_or_default();
        }
        state.info = Some(info);
        self.worldmap_reload_regions(cx);
        self.worldmap_reset_max_y_slider(cx);
        self.worldmap_load_players(root, false, cx);
    }

    pub(crate) fn worldmap_open_selected(&mut self, cx: &mut Context<Self>) {
        let Some(root) = self.maps.world.root_path() else {
            return;
        };
        let info = world_info(&root);
        let state = &mut self.maps.world;
        state.dimension = info.dimensions.first().cloned().unwrap_or_default();
        state.max_y = info.max_y;
        state.min_y = info.min_y;
        state.seed = info.seed.clone();
        state.biomes.clear();
        state.biome_index = None;
        state.biomes_loading = false;
        state.find_status = None;
        state.find_busy = false;
        state.show_slime = false;
        state.find_after_scan = false;
        state.find_open = false;
        state.find_hit = None;
        state.hover = None;
        state.error = None;
        let dimensions = info.dimensions.clone();
        state.info = Some(info);
        if dimensions.is_empty() {
            state.regions.clear();
            for image in state.view.reset() {
                cx.drop_image(image, None);
            }
            cx.notify();
            return;
        }
        self.worldmap_reload_regions(cx);
        self.worldmap_reset_max_y_slider(cx);
        self.worldmap_load_players(root, true, cx);
    }

    fn worldmap_reset_max_y_slider(&mut self, cx: &mut Context<Self>) {
        let state = &mut self.maps.world;
        state.max_y_slider = None;
        state._max_y_sub = None;
        let Some(info) = state.info.as_ref() else {
            return;
        };
        let min = info.min_y as f32;
        let max = info.max_y as f32;
        let current = state.max_y.clamp(info.min_y, info.max_y);
        state.max_y = current;
        let slider = cx.new(|_| {
            SliderState::new()
                .min(min)
                .max(max)
                .step(1.)
                .default_value(current as f32)
        });
        let sub = cx.subscribe(&slider, |this, _, event: &SliderEvent, cx| {
            let (value, release) = match event {
                SliderEvent::Change(value) => (value, false),
                SliderEvent::Release(value) => (value, true),
            };
            let SliderValue::Single(value) = value else {
                return;
            };
            let next = value.round() as i32;
            let Some(info) = this.maps.world.info.as_ref() else {
                return;
            };
            let next = next.clamp(info.min_y, info.max_y);
            if next == this.maps.world.max_y && !release {
                return;
            }
            this.maps.world.max_y = next;
            if release {
                for image in this.maps.world.view.reset() {
                    cx.drop_image(image, None);
                }
            }
            cx.notify();
        });
        state.max_y_slider = Some(slider);
        state._max_y_sub = Some(sub);
    }

    fn worldmap_load_players(&mut self, root: PathBuf, focus: bool, cx: &mut Context<Self>) {
        let state = &mut self.maps.world;
        state.player_gen = state.player_gen.wrapping_add(1);
        let generation = state.player_gen;
        state.players_loading = true;
        if focus {
            state.players.clear();
            state.selected_players.clear();
            state.player_selection_seeded = false;
        }
        let tx = state.event_tx.clone();
        cx.notify();
        elytra_domain::util::spawn(async move {
            let result = tokio::task::spawn_blocking(move || load_players(&root)).await;
            let players = result.unwrap_or_default();
            let _ = tx.send(WorldEvent::Players {
                generation,
                players,
                focus,
            });
        });
    }

    pub(crate) fn worldmap_toggle_player(&mut self, uuid: String, cx: &mut Context<Self>) {
        let state = &mut self.maps.world;
        if state.selected_players.remove(&uuid) {
            cx.notify();
            return;
        }
        state.selected_players.insert(uuid);
        cx.notify();
    }

    fn worldmap_reload_regions(&mut self, cx: &mut Context<Self>) {
        let Some(root) = self.maps.world.root_path() else {
            return;
        };
        let state = &mut self.maps.world;
        let regions = list_region_files(&dimension_dir(&root, &state.dimension));
        state.regions = regions;
        for image in state.view.reset() {
            cx.drop_image(image, None);
        }
        let pairs: Vec<(i32, i32)> = state
            .regions
            .iter()
            .map(|region| (region.x, region.z))
            .collect();
        if let Some(fit) = MapFit::from_regions(&pairs) {
            state.view.request_fit(fit);
        }
        cx.notify();
    }

    pub(crate) fn worldmap_set_dimension(&mut self, index: usize, cx: &mut Context<Self>) {
        let state = &mut self.maps.world;
        let Some(info) = state.info.clone() else {
            return;
        };
        let Some(dimension) = info.dimensions.get(index).cloned() else {
            return;
        };
        state.dimension = dimension;
        state.biomes.clear();
        state.biome_index = None;
        state.biomes_loading = false;
        state.find_status = None;
        state.find_busy = false;
        state.show_slime = false;
        state.find_mode = 0;
        state.find_after_scan = false;
        state.find_hit = None;
        state.hover = None;
        self.worldmap_reload_regions(cx);
        if self.maps.world.find_open && self.maps.world.find_mode == 0 {
            self.worldmap_ensure_biomes(cx);
        }
    }

    pub(crate) fn worldmap_toggle_mod_colors(&mut self, cx: &mut Context<Self>) {
        let state = &mut self.maps.world;
        state.mod_colors = !state.mod_colors;
        for image in state.view.reset() {
            cx.drop_image(image, None);
        }
        cx.notify();
    }

    pub(crate) fn worldmap_toggle_grid(&mut self, cx: &mut Context<Self>) {
        self.maps.world.grid = !self.maps.world.grid;
        cx.notify();
    }

    pub(crate) fn worldmap_toggle_chunk_borders(&mut self, cx: &mut Context<Self>) {
        self.maps.world.chunk_borders = !self.maps.world.chunk_borders;
        cx.notify();
    }
}
