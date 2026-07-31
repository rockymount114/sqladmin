use indicatif::{ProgressBar, ProgressStyle};
use std::time::Duration;

/// Create a styled spinner progress indicator.
#[allow(dead_code)]
pub fn create_spinner(message: &'static str) -> ProgressBar {
    let pb = ProgressBar::new_spinner();
    pb.set_style(
        ProgressStyle::default_spinner()
            .tick_chars("⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏")
            .template("{spinner:.green} {msg}")
            .expect("Valid template"),
    );
    pb.set_message(message);
    pb.enable_steady_tick(Duration::from_millis(100));
    pb
}

/// Create a bounded progress bar for tracking completion percentage.
#[allow(dead_code)]
pub fn create_progress_bar(total: u64, message: &'static str) -> ProgressBar {
    let pb = ProgressBar::new(total);
    pb.set_style(
        ProgressStyle::default_bar()
            .template("[{elapsed_precise}] [{bar:40.cyan/blue}] {pos}/{len} {msg}")
            .expect("Valid template")
            .progress_chars("#>-"),
    );
    pb.set_message(message);
    pb
}
