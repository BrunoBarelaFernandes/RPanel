
use std::fs;
use serde;
use crate::modelos::{Labels, Config};
use tauri::Manager;


fn inicializar_config(app: &tauri::AppHandle) -> std::path::PathBuf {
    let destino = app.path()
        .app_config_dir()
        .expect("ERRO: Caminho config")
        .join("config.json");

    if !destino.exists() {
        let origem = app.path()
            .resource_dir()
            .expect("ERRO: Caminho recursos")
            .join("_up_")
            .join("RPanelData")
            .join("config")
            .join("config.json");

        fs::create_dir_all(destino.parent().unwrap()).unwrap();
        fs::copy(origem, &destino).unwrap();
    }

    destino
}


pub(crate) fn config_idioma(app: tauri::AppHandle) -> String {
    let caminho = inicializar_config(&app);

    let dados = fs::read_to_string(&caminho).unwrap();
    let config: Config = serde_json::from_str(&dados).unwrap();

    config.idioma.to_string()
}


#[tauri::command]
pub(crate) fn idioma(app: tauri::AppHandle) -> Labels {
    let mut idioma = config_idioma(app.clone());

    if idioma == "" || idioma == "indefinido" || idioma == "indefined" {
        idioma = "English".to_string();
    }

    let arquivo_idioma = format!("{}.json", idioma);

    let pasta_idiomas = app.path()
        .resource_dir()
        .expect("ERRO: Caminho idiomas")
        .join("_up_")
        .join("RPanelData")
        .join("idiomas");

    let caminho = pasta_idiomas.join(arquivo_idioma);
    let caminho_padrao = pasta_idiomas.join("English.json");

    let dados = fs::read_to_string(&caminho)
        .unwrap_or_else(|e| {
            eprintln!("Erro ao carregar idioma: {}", e);
            fs::read_to_string(&caminho_padrao).unwrap()
        });

    let labels: Labels = match serde_json::from_str(&dados) {
        Ok(labels) => labels,
        Err(e) => {
            eprintln!("Erro ao interpretar JSON: {}", e);
            let dados_padrao = fs::read_to_string(&caminho_padrao).unwrap();
            serde_json::from_str(&dados_padrao).unwrap()
        }
    };

    labels
}


#[tauri::command]
pub(crate) fn lista_idiomas(app: tauri::AppHandle) -> Vec<String> {
    let caminho = app.path()
        .resource_dir()
        .expect("ERRO: Caminho idiomas")
        .join("_up_")
        .join("RPanelData")
        .join("idiomas");

    let dados = fs::read_dir(&caminho).unwrap();
    let mut idiomas: Vec<String> = Vec::new();

    for d in dados {
        let nome = d.unwrap().file_name().to_string_lossy().to_string();

        if nome.ends_with(".json") {
            idiomas.push(nome.trim_end_matches(".json").to_string());
        }
    }

    idiomas
}


#[tauri::command]
pub(crate) fn mudar_idioma(app: tauri::AppHandle, idioma: String) {
    let caminho = inicializar_config(&app);

    let dados = fs::read_to_string(&caminho).unwrap();
    let mut config: Config = serde_json::from_str(&dados).unwrap();

    config.idioma = idioma;

    let c = serde_json::to_string_pretty(&config).unwrap();
    fs::write(&caminho, c).unwrap();
}
