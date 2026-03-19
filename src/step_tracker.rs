use colored::*;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct Step {
    pub key: String,
    pub label: String,
    pub status: StepStatus,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum StepStatus {
    Pending,
    Running,
    Done,
    Error,
    Skipped,
}

pub struct StepTracker {
    pub title: String,
    pub steps: Vec<Step>,
}

impl StepTracker {
    pub fn new(title: String) -> Self {
        Self {
            title,
            steps: Vec::new(),
        }
    }

    pub fn add(&mut self, key: &str, label: &str) {
        if !self.steps.iter().any(|s| s.key == key) {
            self.steps.push(Step {
                key: key.to_string(),
                label: label.to_string(),
                status: StepStatus::Pending,
                detail: String::new(),
            });
        }
    }

    pub fn start(&mut self, key: &str, detail: Option<&str>) {
        self.update(key, StepStatus::Running, detail);
    }

    pub fn complete(&mut self, key: &str, detail: Option<&str>) {
        self.update(key, StepStatus::Done, detail);
    }

    pub fn error(&mut self, key: &str, detail: Option<&str>) {
        self.update(key, StepStatus::Error, detail);
    }

    pub fn skip(&mut self, key: &str, detail: Option<&str>) {
        self.update(key, StepStatus::Skipped, detail);
    }

    fn update(&mut self, key: &str, status: StepStatus, detail: Option<&str>) {
        if let Some(step) = self.steps.iter_mut().find(|s| s.key == key) {
            step.status = status;
            if let Some(d) = detail {
                step.detail = d.to_string();
            }
        } else {
            // If not present, add it
            self.steps.push(Step {
                key: key.to_string(),
                label: key.to_string(),
                status,
                detail: detail.unwrap_or("").to_string(),
            });
        }
    }

    pub fn render(&self) {
        println!("{}", self.title.cyan());

        for step in &self.steps {
            let symbol = match step.status {
                StepStatus::Done => "●".green(),
                StepStatus::Pending => "○".bright_black(),
                StepStatus::Running => "○".cyan(),
                StepStatus::Error => "●".red(),
                StepStatus::Skipped => "○".yellow(),
            };

            let label_color = match step.status {
                StepStatus::Pending => step.label.bright_black(),
                _ => step.label.white(),
            };

            if step.detail.is_empty() {
                println!("├─ {} {}", symbol, label_color);
            } else {
                let detail_text = format!("({})", step.detail).bright_black();
                println!("├─ {} {} {}", symbol, label_color, detail_text);
            }
        }
    }
}
