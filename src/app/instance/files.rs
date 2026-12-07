use super::*;

use elytra_domain::game::updates::{ResourceListResult, ScanFilter, list_dir_detailed};

impl Shell {
    pub(crate) fn load_instance_file_details(
        &mut self,
        version_id: &str,
        kind: &str,
        force: bool,
        cx: &mut Context<Self>,
    ) {
        let key = format!("{version_id}/{kind}");
        let files: Vec<String> = self
            .instance
            .detail_items
            .iter()
            .filter(|item| {
                item.enabled
                    && !item.is_dir
                    && if kind == "mods" {
                        item.name.to_lowercase().ends_with(".jar")
                    } else {
                        item.name.to_lowercase().ends_with(".zip")
                    }
            })
            .map(|item| item.name.clone())
            .collect();
        if force {
            self.instance.file_detail_cache.remove(&key);
            self.instance.file_detail_complete.remove(&key);
        }
        let cached = self.instance.file_detail_cache.get(&key).cloned();
        let complete = self.instance.file_detail_complete.contains(&key);
        if let Some(cached) = cached {
            self.instance.file_details = cached.clone();
            self.instance.file_details_for = Some(key.clone());
            self.instance.file_details_network_error = false;
            self.instance.file_identify_failed.clear();
            self.instance.file_identify_pending = files
                .iter()
                .filter(|file| !cached.contains_key(*file))
                .cloned()
                .collect();
            self.instance.file_details_loading = !complete;
            self.load_instance_detail_icons(cx);
            if complete {
                self.instance.file_identify_pending.clear();
                self.instance.file_details_loading = false;
                cx.notify();
                return;
            }
        } else {
            let same_target = self.instance.file_details_for.as_deref() == Some(key.as_str());
            if !same_target {
                self.instance.file_details.clear();
            }
            self.instance.file_details_for = Some(key.clone());
            self.instance.file_details_loading = !files.is_empty();
            self.instance.file_details_network_error = false;
            self.instance.file_identify_failed.clear();
            self.instance.file_identify_pending = files.iter().cloned().collect();
        }
        if files.is_empty() {
            self.instance
                .file_detail_cache
                .insert(key.clone(), HashMap::new());
            self.instance.file_detail_complete.insert(key);
            self.instance.file_details_loading = false;
            cx.notify();
            return;
        }
        self.instance.file_detail_gen = self.instance.file_detail_gen.wrapping_add(1);
        let generation = self.instance.file_detail_gen;
        cx.notify();

        let dir = self.game_dir.join("versions").join(version_id).join(kind);
        let filter = if kind == "mods" {
            ScanFilter::Jar
        } else {
            ScanFilter::Zip
        };
        let (tx, rx) = futures::channel::oneshot::channel();
        std::thread::spawn(move || {
            let result = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .map(|runtime| runtime.block_on(list_dir_detailed(&dir, filter)))
                .unwrap_or(ResourceListResult {
                    files: Vec::new(),
                    network_error: true,
                });
            let _ = tx.send(result);
        });

        cx.spawn(async move |this, cx| {
            let result = rx.await.unwrap_or(ResourceListResult {
                files: Vec::new(),
                network_error: true,
            });
            this.update(cx, |this, cx| {
                if this.instance.file_detail_gen != generation {
                    return;
                }
                let details = result
                    .files
                    .into_iter()
                    .map(|detail| (detail.file_name.clone(), detail))
                    .collect::<HashMap<_, _>>();
                let failed = details
                    .values()
                    .filter(|detail| detail.project_id.is_none())
                    .map(|detail| detail.file_name.clone())
                    .collect();
                this.instance
                    .file_detail_cache
                    .insert(key.clone(), details.clone());
                this.instance.file_detail_complete.insert(key.clone());
                if this.instance.file_details_for.as_deref() != Some(key.as_str()) {
                    return;
                }
                this.instance.file_details = details;
                this.instance.file_details_loading = false;
                this.instance.file_details_network_error = result.network_error;
                this.instance.file_identify_pending.clear();
                this.instance.file_identify_failed = failed;
                this.load_instance_detail_icons(cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn load_instance_detail_icons(&mut self, cx: &mut Context<Self>) {
        let urls: Vec<String> = self
            .instance
            .file_details
            .values()
            .filter_map(|detail| detail.icon_url.clone())
            .collect();
        self.load_community_icons(urls, cx);
    }
}
