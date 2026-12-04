use super::defaults::default_abort;
use super::*;

impl Default for AutoTasks {
    fn default() -> Self {
        Self {
            pre_launch: Vec::new(),
            on_crash: vec![AutoTaskStep {
                id: 0,
                enabled: true,
                action: AutoTaskAction::PackCrashLogs,
            }],
            post_exit: vec![AutoTaskStep {
                id: 0,
                enabled: true,
                action: AutoTaskAction::RecordMods,
            }],
            pre_on_failure: default_abort(),
        }
    }
}

impl AutoTasks {
    pub fn phase(&self, phase: usize) -> &[AutoTaskStep] {
        match phase {
            0 => &self.pre_launch,
            1 => &self.on_crash,
            _ => &self.post_exit,
        }
    }

    pub fn phase_mut(&mut self, phase: usize) -> &mut Vec<AutoTaskStep> {
        match phase {
            0 => &mut self.pre_launch,
            1 => &mut self.on_crash,
            _ => &mut self.post_exit,
        }
    }
}

pub(super) fn split_args(text: &str) -> Vec<String> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(str::to_string)
        .collect()
}

fn to_domain_steps(steps: &[AutoTaskStep]) -> Vec<DomainAutoTaskStep> {
    steps
        .iter()
        .map(|step| DomainAutoTaskStep {
            enabled: step.enabled,
            action: match &step.action {
                AutoTaskAction::BackupSaves { scope, keep } => DomainAutoTaskAction::BackupSaves {
                    scope: match scope {
                        BackupScope::All => DomainBackupScope::All,
                        BackupScope::Selected { worlds } => DomainBackupScope::Selected {
                            worlds: worlds.clone(),
                        },
                    },
                    keep: *keep,
                },
                AutoTaskAction::RecordMods => DomainAutoTaskAction::RecordMods,
                AutoTaskAction::PackCrashLogs => DomainAutoTaskAction::PackCrashLogs,
                AutoTaskAction::Command {
                    command,
                    timeout_secs,
                } => DomainAutoTaskAction::Command {
                    command: command.clone(),
                    timeout_secs: *timeout_secs,
                },
            },
        })
        .collect()
}

fn from_domain_steps(steps: &[DomainAutoTaskStep], next_id: &mut u64) -> Vec<AutoTaskStep> {
    steps
        .iter()
        .map(|step| {
            *next_id += 1;
            AutoTaskStep {
                id: *next_id,
                enabled: step.enabled,
                action: match &step.action {
                    DomainAutoTaskAction::BackupSaves { scope, keep } => {
                        AutoTaskAction::BackupSaves {
                            scope: match scope {
                                DomainBackupScope::All => BackupScope::All,
                                DomainBackupScope::Selected { worlds } => BackupScope::Selected {
                                    worlds: worlds.clone(),
                                },
                            },
                            keep: *keep,
                        }
                    }
                    DomainAutoTaskAction::RecordMods => AutoTaskAction::RecordMods,
                    DomainAutoTaskAction::PackCrashLogs => AutoTaskAction::PackCrashLogs,
                    DomainAutoTaskAction::Command {
                        command,
                        timeout_secs,
                    } => AutoTaskAction::Command {
                        command: command.clone(),
                        timeout_secs: *timeout_secs,
                    },
                },
            }
        })
        .collect()
}

pub(crate) fn to_domain_auto_tasks(tasks: &AutoTasks) -> DomainAutoTasks {
    DomainAutoTasks {
        pre_launch: to_domain_steps(&tasks.pre_launch),
        on_crash: to_domain_steps(&tasks.on_crash),
        post_exit: to_domain_steps(&tasks.post_exit),
        pre_on_failure: if tasks.pre_on_failure == "continue" {
            AutoTaskFailure::Continue
        } else {
            AutoTaskFailure::Abort
        },
    }
}

pub(super) fn from_domain_auto_tasks(tasks: &DomainAutoTasks) -> AutoTasks {
    let mut next_id = 0;
    AutoTasks {
        pre_launch: from_domain_steps(&tasks.pre_launch, &mut next_id),
        on_crash: from_domain_steps(&tasks.on_crash, &mut next_id),
        post_exit: from_domain_steps(&tasks.post_exit, &mut next_id),
        pre_on_failure: match tasks.pre_on_failure {
            AutoTaskFailure::Continue => "continue".into(),
            AutoTaskFailure::Abort => "abort".into(),
        },
    }
}
