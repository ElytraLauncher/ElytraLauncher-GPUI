use super::*;

impl Shell {
    pub(crate) fn worldmap_set_find_mode(&mut self, mode: usize, cx: &mut Context<Self>) {
        let state = &mut self.maps.world;
        state.find_mode = mode;
        state.show_slime = mode == 1;
        state.find_status = None;
        state.find_busy = false;
        state.find_gen = state.find_gen.wrapping_add(1);
        if mode == 0 {
            self.worldmap_ensure_biomes(cx);
        }
        cx.notify();
    }

    pub(crate) fn worldmap_set_biome(&mut self, index: usize, cx: &mut Context<Self>) {
        self.maps.world.biome_index = Some(index);
        cx.notify();
    }

    pub(crate) fn worldmap_ensure_biomes(&mut self, cx: &mut Context<Self>) {
        let state = &mut self.maps.world;
        if state.biomes_loading || !state.biomes.is_empty() {
            return;
        }
        let Some(root) = state.root_path() else {
            return;
        };
        let dimension = state.dimension.clone();
        let max_y = state.max_y;
        state.biome_gen = state.biome_gen.wrapping_add(1);
        let generation = state.biome_gen;
        state.biomes_loading = true;
        state.find_status = Some(t!("worldPreview.scanning").to_string());
        let tx = state.event_tx.clone();
        cx.notify();
        elytra_domain::util::spawn(async move {
            let result =
                tokio::task::spawn_blocking(move || list_biomes(&root, &dimension, max_y)).await;
            let (biomes, error) = match result {
                Ok(biomes) => (biomes, None),
                Err(error) => (Vec::new(), Some(error.to_string())),
            };
            let _ = tx.send(WorldEvent::Biomes {
                generation,
                biomes,
                error,
            });
        });
    }

    pub(crate) fn worldmap_find(&mut self, cx: &mut Context<Self>) {
        if self.maps.world.find_busy {
            return;
        }
        let Some(root) = self.maps.world.root_path() else {
            return;
        };
        self.maps.world.find_hit = None;
        let state = &self.maps.world;
        let (cx0, cz0) = state.view.center_block();
        if state.find_mode == 1 {
            let Some(seed) = state.seed_value() else {
                self.show_toast(t!("worldPreview.seedMissing").to_string(), cx);
                return;
            };
            let state = &mut self.maps.world;
            state.show_slime = true;
            state.find_gen = state.find_gen.wrapping_add(1);
            let generation = state.find_gen;
            state.find_busy = true;
            state.find_status = Some(t!("worldPreview.scanning").to_string());
            let tx = state.event_tx.clone();
            cx.notify();
            elytra_domain::util::spawn(async move {
                let list = tokio::task::spawn_blocking(move || {
                    elytra_seedmap::find_slime_chunks_seed(seed, cx0, cz0, SLIME_SEARCH_RADIUS)
                })
                .await;
                let hit = list.ok().and_then(|list| {
                    list.first()
                        .map(|chunk| (chunk.x * 16 + 8, chunk.z * 16 + 8))
                });
                let status = match hit {
                    Some((x, z)) => Some(
                        t!("worldPreview.foundAt", x = x.to_string(), z = z.to_string())
                            .to_string(),
                    ),
                    None => Some(t!("worldPreview.noFind").to_string()),
                };
                let _ = tx.send(WorldEvent::Find {
                    generation,
                    hit,
                    status,
                    error: None,
                });
            });
            return;
        }
        if state.biomes.is_empty() || state.biome_index.is_none() {
            self.maps.world.find_after_scan = true;
            self.worldmap_ensure_biomes(cx);
            return;
        }
        let Some(biome) = state
            .biome_index
            .and_then(|index| state.biomes.get(index))
            .map(|biome| biome.biome.clone())
        else {
            return;
        };
        let dimension = state.dimension.clone();
        let max_y = state.max_y;
        let state = &mut self.maps.world;
        state.find_gen = state.find_gen.wrapping_add(1);
        let generation = state.find_gen;
        state.find_busy = true;
        state.find_status = Some(t!("worldPreview.finding").to_string());
        let tx = state.event_tx.clone();
        cx.notify();
        elytra_domain::util::spawn(async move {
            let result = tokio::task::spawn_blocking(move || {
                find_biome(&root, &dimension, max_y, &biome, cx0, cz0)
            })
            .await;
            let (hit, status, error) = match result {
                Ok(Some(hit)) => (
                    Some((hit.x, hit.z)),
                    Some(
                        t!(
                            "worldPreview.foundAt",
                            x = hit.x.to_string(),
                            z = hit.z.to_string()
                        )
                        .to_string(),
                    ),
                    None,
                ),
                Ok(None) => (None, Some(t!("worldPreview.noFind").to_string()), None),
                Err(error) => (None, None, Some(error.to_string())),
            };
            let _ = tx.send(WorldEvent::Find {
                generation,
                hit,
                status,
                error,
            });
        });
    }
}
