use anyhow::Result;
use dialoguer::Confirm;
use tracing::warn;

/// Prompts user for confirmation before executing dangerous or destructive actions.
/// If `yes_flag` is true, automatically returns true (skips prompt for automation).
pub fn confirm_action(prompt_message: &str, yes_flag: bool) -> Result<bool> {
    if yes_flag {
        return Ok(true);
    }

    warn!("Prompting user for confirmation: {}", prompt_message);
    let confirmed = Confirm::new()
        .with_prompt(prompt_message)
        .default(false)
        .interact()?;

    Ok(confirmed)
}
