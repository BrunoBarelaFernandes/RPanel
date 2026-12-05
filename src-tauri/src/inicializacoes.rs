use std::{env, fs, path::PathBuf};
use std::process::Command;
use crate::modelos::ConfigStart;

#[tauri::command]
pub (crate) fn listar_autostart() -> Vec<ConfigStart>{
    let mut processos: Vec<ConfigStart> = Vec::new();
    let Some(diretorio_raiz) = env::var_os("HOME").map(PathBuf::from) else {
        return vec![];
    };

    let autostart = diretorio_raiz.join(".config/autostart");

    if let Err(erro) = fs::create_dir_all(&autostart) {
        eprintln!("Erro ao criar a pasta: {erro}");
          return vec![];
    }

    let Ok(arquivos) = fs::read_dir(&autostart) else {
          return vec![];
    };

    let requisitos = [
        "[Desktop Entry]",
        "Type=",
        "Name=",
        "Exec=",
        "Terminal=",
        "Hidden=",
    ];

    for resultado_arquivo in arquivos {
        let mut tipo = "Application".to_string();
        let mut nome = "".to_string();
        let mut exec = "".to_string();
        let mut terminal = false;
        let mut hidden = true;
        let mut inicializacao = false;

        let Ok(arquivo) = resultado_arquivo else {
            continue;
        };

        let caminho_arquivo = arquivo.path();

        let Ok(mut conteudo) = fs::read_to_string(&caminho_arquivo) else {continue;};

        let possui_requisitos = requisitos
            .iter()
            .all(|requisito| conteudo.contains(requisito));

        if !possui_requisitos {continue;}



        for c in conteudo.clone().lines() {
            if c.starts_with("Name=") {
                nome = c.replace("Name=", "");
            }
            if c.starts_with("Exec=") {
                exec = c.replace("Exec=", "");
            }
            if c.starts_with("Terminal=") {
                terminal = c.replace("Terminal=", "") == "true";
            }
            if c.starts_with("Hidden=") {
                hidden = c.replace("Hidden=", "") == "true";
            }
        }


        processos.push(ConfigStart {
            arquivo: arquivo.file_name().to_string_lossy().into_owned(),
            tipo,
            nome,
            exec,
            terminal,
            hidden,
            inicializacao
        });
    }
    processos
}


#[tauri::command]
pub (crate) fn desktop(dados: ConfigStart){
    let Some(diretorio_raiz) = env::var_os("HOME").map(PathBuf::from) else {
        return;
    };

    let autostart = diretorio_raiz.join(".config/autostart");

    if let Err(erro) = fs::create_dir_all(&autostart) {
        eprintln!("Erro ao criar a pasta: {erro}");
          return;
    }

    let desktop = autostart.join(&dados.arquivo);

    let arq = format!("
[Desktop Entry]
Name={}
Exec={}
Terminal={}
Type=Application
Hidden={}
    ", dados.nome, dados.exec, dados.terminal, dados.hidden);
    
    
    if let Err(erro) = fs::write(desktop, arq) {
        println!("Erro ao gravar o arquivo: {erro}");
        return;
    }}


#[tauri::command]
pub (crate) fn del_desktop(desktop: String){
    let Some(diretorio_raiz) = env::var_os("HOME").map(PathBuf::from) else {
        return;
    };

    let autostart = diretorio_raiz.join(".config/autostart");

    let desk = autostart.join(&desktop);

    if let Err(erro) = fs::remove_file(desk){
        eprintln!("Erro ao deletar arquivo .desktop: {erro}");
        return;
    }
}