use super::general;
use std::process::Command;

pub fn set_volume(card_index: &str, control_name: &str, volume: i32) -> Result<(), String> {

    let output = Command::new("amixer")
        .args(&[
            "-c",
            card_index,
            "set",
            control_name,
            &format!("{}", volume),
        ])
        .output()
        .map_err(|e| e.to_string())?;

    if output.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).to_string())
    }
}

pub fn get_volume(card_index: &str, control_name: &str) -> Result<i32, String> {

    let output = Command::new("amixer")
        .args(&["-c", &card_index, "get", control_name])
        .output()
        .map_err(|e| e.to_string())?;

    if output.status.success() {
        let stdout = String::from_utf8_lossy(&output.stdout);
        let volume = general::parse_value_from_amixer_output(&stdout)?;
        Ok(volume)
    } else {
        Err(String::from_utf8_lossy(&output.stderr).to_string())
    }
}
// Driver bug workaround: setting input gain leaves the outputs in a weird state
// (volume jumps) until they are moved. Moving each one down a raw step and back,
// based on its actual ALSA value, restores it. Same approach as rme-control-cli.
pub fn nudge_volume(card_index: &str, control_name: &str) -> Result<(), String> {
    let raw = get_volume(card_index, control_name)?;
    let nudge = if raw > 0 { raw - 1 } else { 1 };
    set_volume(card_index, control_name, nudge)?;
    set_volume(card_index, control_name, raw)
}
