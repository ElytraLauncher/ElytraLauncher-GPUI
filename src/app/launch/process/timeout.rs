use super::super::*;

impl Shell {
    pub(super) fn schedule_launch_reset(&mut self, seq: u64, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(1500))
                .await;
            this.update(cx, |this, cx| {
                if this.launch.seq == seq && this.launch.phase == LaunchPhase::Done {
                    this.reset_launch();
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    pub(super) fn start_launch_timeout(&mut self, seq: u64, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_secs(90))
                .await;
            this.update(cx, |this, cx| {
                let waiting = this.launch.seq == seq
                    && this.launch.phase == LaunchPhase::Running
                    && this
                        .launch
                        .steps
                        .get(3)
                        .is_some_and(|step| step.status == StepStatus::Running);
                if !waiting {
                    return;
                }
                let version = this.launch.running_version.clone().unwrap_or_default();
                this.set_launch_step(3, StepStatus::Done);
                this.launch.phase = LaunchPhase::Done;
                this.launch.alert = Some(this.timeout_alert(&version));
                this.schedule_launch_reset(seq, cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}
