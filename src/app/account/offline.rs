use super::*;

impl Shell {
    pub(crate) fn schedule_offline_avatar(&mut self, cx: &mut Context<Self>) {
        self.accounts.offline_avatar_gen += 1;
        let generation = self.accounts.offline_avatar_gen;
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(250))
                .await;
            this.update(cx, |this, cx| {
                if this.accounts.offline_avatar_gen != generation {
                    return;
                }
                let name = this
                    .accounts
                    .offline_input
                    .read(cx)
                    .value()
                    .trim()
                    .to_string();
                if this.accounts.offline_avatar_name == name {
                    return;
                }
                this.accounts.offline_avatar_name = name.clone();
                let head = offline_head(&name);
                this.accounts.offline_avatar = head.clone();
                if let Some(head) = head {
                    this.accounts.offline_heads.insert(name, head);
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub(crate) fn schedule_offline_save(&mut self, cx: &mut Context<Self>) {
        self.accounts.offline_save_gen += 1;
        let generation = self.accounts.offline_save_gen;
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(1000))
                .await;
            this.update(cx, |this, cx| {
                if this.accounts.offline_save_gen != generation {
                    return;
                }
                let name = this
                    .accounts
                    .offline_input
                    .read(cx)
                    .value()
                    .trim()
                    .to_string();
                if name.is_empty() {
                    return;
                }
                let _ = elytra_domain::auth::offline::save(&name);
                this.accounts.offline.retain(|item| item != &name);
                this.accounts.offline.push(name.clone());
                if let Some(head) = offline_head(&name) {
                    this.accounts.offline_heads.insert(name, head);
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub(crate) fn ensure_offline_heads(&mut self, cx: &mut Context<Self>) {
        let names: Vec<String> = self
            .accounts
            .offline
            .iter()
            .rev()
            .take(6)
            .cloned()
            .collect();
        let mut changed = false;
        for name in names {
            if self.accounts.offline_heads.contains_key(&name) {
                continue;
            }
            if let Some(head) = offline_head(&name) {
                self.accounts.offline_heads.insert(name, head);
                changed = true;
            }
        }
        if changed {
            cx.notify();
        }
    }
}
