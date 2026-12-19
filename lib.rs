use std::fs;
use std::path::PathBuf;
use tauri::{AppHandle, Manager};

fn storage_path(app: &AppHandle, key: &str) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("Erro ao obter app_data_dir: {e}"))?;
    fs::create_dir_all(&dir).map_err(|e| format!("Erro ao criar diretorio: {e}"))?;
    let safe_key: String = key
        .chars()
        .filter(|c| c.is_alphanumeric() || *c == '_' || *c == '-')
        .collect();
    Ok(dir.join(format!("{safe_key}.json")))
}

#[tauri::command]
fn load_inventory(app: AppHandle, key: String) -> Result<Option<serde_json::Value>, String> {
    let path = storage_path(&app, &key)?;
    if !path.exists() {
        return Ok(None);
    }
    let content = fs::read_to_string(path).map_err(|e| format!("Erro ao ler arquivo: {e}"))?;
    let parsed: serde_json::Value =
        serde_json::from_str(&content).map_err(|e| format!("JSON invalido: {e}"))?;
    Ok(Some(parsed))
}

#[tauri::command]
fn save_inventory(app: AppHandle, key: String, data: String) -> Result<(), String> {
    let path = storage_path(&app, &key)?;
    fs::write(path, data).map_err(|e| format!("Erro ao salvar arquivo: {e}"))?;
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![load_inventory, save_inventory])
        .run(tauri::generate_context!())
        .expect("erro ao executar Che Bello");
}
