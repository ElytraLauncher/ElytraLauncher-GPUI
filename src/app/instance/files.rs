use super::*;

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
        let (tx, mut rx) = futures::channel::mpsc::unbounded();
        std::thread::spawn(move || {
            let Ok(runtime) = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
            else {
                return;
            };
            runtime.block_on(async move {
                let fetches = futures::stream::iter(files.into_iter().map(|file_name| {
                    let dir = dir.clone();
                    let tx = tx.clone();
                    async move {
                        let detail =
                            elytra_domain::game::updates::identify_one_file(&dir, &file_name).await;
                        let _ = tx.unbounded_send((file_name, detail));
                    }
                }))
                .buffer_unordered(6);
                fetches.for_each(|_| async {}).await;
            });
        });

        cx.spawn(async move |this, cx| {
            while let Some((file_name, detail)) = rx.next().await {
                this.update(cx, |this, cx| {
                    if let Some(detail) = &detail {
                        this.instance
                            .file_detail_cache
                            .entry(key.clone())
                            .or_default()
                            .insert(file_name.clone(), detail.clone());
                    }
                    if this.instance.file_detail_gen != generation
                        || this.instance.file_details_for.as_deref() != Some(key.as_str())
                    {
                        return;
                    }
                    this.instance.file_identify_pending.remove(&file_name);
                    match detail {
                        Some(detail) => {
                            if let Some(url) = detail.icon_url.clone() {
                                this.load_community_icons(vec![url], cx);
                            }
                            this.instance.file_details.insert(file_name, detail);
                        }
                        None => {
                            this.instance.file_identify_failed.insert(file_name);
                        }
                    }
                    cx.notify();
                })
                .ok();
            }
            this.update(cx, |this, cx| {
                if this.instance.file_detail_gen != generation {
                    return;
                }
                this.instance.file_detail_complete.insert(key.clone());
                if this.instance.file_details_for.as_deref() == Some(key.as_str()) {
                    this.instance.file_details_loading = false;
                    this.instance.file_identify_pending.clear();
                    this.load_instance_detail_icons(cx);
                    cx.notify();
                }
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
