//! Les sorties MIDI du système (midir) : le piano branché en USB en fait partie.

use midir::{MidiOutput, MidiOutputConnection};

use crate::player::MidiSink;

const CLIENT_NAME: &str = "Notara";

/// Les noms des sorties MIDI disponibles.
pub fn output_names() -> Result<Vec<String>, String> {
    let output = MidiOutput::new(CLIENT_NAME).map_err(|e| e.to_string())?;
    Ok(output
        .ports()
        .iter()
        .filter_map(|port| output.port_name(port).ok())
        .collect())
}

/// Ouvre la sortie qui porte ce nom.
pub fn connect(name: &str) -> Result<MidiOutputConnection, String> {
    let output = MidiOutput::new(CLIENT_NAME).map_err(|e| e.to_string())?;
    let port = output
        .ports()
        .into_iter()
        .find(|port| output.port_name(port).is_ok_and(|n| n == name))
        .ok_or_else(|| format!("la sortie MIDI « {name} » n'est plus branchée"))?;
    output
        .connect(&port, "Notara lecture")
        .map_err(|e| format!("impossible d'ouvrir « {name} » : {e}"))
}

impl MidiSink for MidiOutputConnection {
    fn send(&mut self, bytes: &[u8]) -> Result<(), String> {
        MidiOutputConnection::send(self, bytes).map_err(|e| e.to_string())
    }
}
