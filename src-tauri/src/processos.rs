
use sysinfo::{ProcessesToUpdate, ProcessRefreshKind};
use std::{thread, time::Duration};
use std::time::Instant;
use std::sync::{Arc, Mutex, mpsc};
use std::{process::Command};
use std::fs;
use std::path::PathBuf;
use std::path::Path;
use icon_finder::find_icon;
use crate::{ModulosProcessos::{app, flatpak, snap, steam}, modelos::DadosProcesso};
use tauri::Emitter;
use std::collections::HashMap;
use crate::MONITOR_PROCESSOS;
use std::collections::HashSet;
use crate::gpu;
use crate::MONITOR;

fn corretor_nome(nome: &str)->String{
let nomes: HashMap<String, String> = HashMap::from([
    ("oosplash".to_string(), "LibreOffice".to_string()),
    ("HytaleClient".to_string(), "Hytale".to_string()),
]);

if let Some(n) = nomes.get(nome){n.to_string()}
else{nome.to_string()}

}

pub(crate) fn encontrar_desktop(nome: &str) -> Option<PathBuf> {
    let home = std::env::var("HOME").unwrap();
    let diretorios = [
        "/usr/share/applications".to_string(),
        format!("{}/.local/share/applications", home),
        "/var/lib/flatpak/exports/share/applications".to_string(),
        format!("{}/.local/share/flatpak/exports/share/applications", home),
        format!("{}/.local/share/flatpak/app/", home),
        "/var/lib/flatpak/app/".to_string(),
        "/var/lib/snapd/desktop/applications".to_string(),
    ];

    for diretorio in diretorios {
        let Ok(arquivos) = fs::read_dir(diretorio) else {continue;};

        for arquivo in arquivos.flatten() {
            let caminho = arquivo.path();

            if caminho.extension().and_then(|v| v.to_str()) != Some("desktop") {continue;}

            let arquivo_nome = caminho
                .file_stem()
                .and_then(|v| v.to_str())
                .unwrap_or("");

            if arquivo_nome.to_lowercase().contains(&nome.to_lowercase()) {
                return Some(caminho);
            }
        }
    }

    None
}




fn extrair_nome_icone(caminho: &Path) -> Option<String> {
    let conteudo = fs::read_to_string(caminho).ok()?;

    for linha in conteudo.lines() {
        if let Some(icone) = linha.strip_prefix("Icon=") {
            return Some(icone.trim().to_string());
        }
    }

    None
}


pub(crate) fn resolver_icone(nome: String)->String{
    let mut valor_icone="".to_string();
    if let Some(caminho) = encontrar_desktop(&nome) {
        if let Some(icone) = extrair_nome_icone(&caminho) {
            let ico = find_icon(&icone, 128);
            match ico {
                Some(caminho) => valor_icone = std::fs::canonicalize(&caminho.display().to_string())
                .unwrap_or(caminho.display().to_string().into())
                .to_string_lossy()
                .into_owned(),
                None => valor_icone = "".to_string(),
            }
        }

    }else{
        let ico = find_icon(&nome, 128);
        match ico {
            Some(caminho) => valor_icone = std::fs::canonicalize(&caminho.display().to_string())
                .unwrap_or(caminho.display().to_string().into())
                .to_string_lossy()
                .into_owned(),
            None => {
                let ico2 = nome.split('-').next()
                .and_then(|nome| find_icon(nome, 128));
                
                match ico2 {
                    Some(caminho) => valor_icone = std::fs::canonicalize(&caminho.display().to_string())
                .unwrap_or(caminho.display().to_string().into())
                .to_string_lossy()
                .into_owned(),
                    None => valor_icone = "".to_string(),
                }
            },
        }
    }
    valor_icone
}


pub(crate) fn pids_da_arvore(pid_principal: u32) -> Vec<u32> {
    let mut visitados = HashSet::new();
    let mut pendentes = vec![pid_principal];

    while let Some(pid) = pendentes.pop() {
        if !visitados.insert(pid) {
            continue;
        }

        let caminho = format!("/proc/{}/task", pid);

        let Ok(threads) = fs::read_dir(caminho) else {
            continue;
        };

        for thread in threads.flatten() {
            let caminho = thread.path().join("children");

            let Ok(conteudo) = fs::read_to_string(caminho) else {
                continue;
            };

            for filho in conteudo.split_whitespace() {
                if let Ok(filho) = filho.parse::<u32>() {
                    if !visitados.contains(&filho) {
                        pendentes.push(filho);
                    }
                }
            }
        }
    }

    let mut pids: Vec<u32> = visitados.into_iter().collect();

    pids.sort_unstable();

    pids
}


fn filtro_pids() -> (Vec<u32>, Vec<u32>) {
    let saida = Command::new("systemctl")
        .args([
            "--user",
            "list-units",
            "--state=running",
            "--no-legend",
            "--plain",
        ])
        .output()
        .unwrap();

    let texto = String::from_utf8(saida.stdout).unwrap();
    let mut pids = Vec::new();
    let mut pids_jogos_steam = Vec::new();

    for linha in texto.lines() {
        let Some(nome) = linha.split_whitespace().next() else {
            continue;
        };



        if nome.starts_with("app-flatpak-") && nome.ends_with(".scope") {
            let pid = flatpak::pid(nome);
            if pid != 0 {
                pids.push(pid);
            }
        } else if nome.starts_with("app-") {
            let pid = app::pid(nome);
            if pid != 0 {
                pids.push(pid);

                if nome.to_lowercase().contains("steam") {
                    //println!("PID JOGO STEAM ENTRADA: {}", pid);
                        pids_jogos_steam.push(pid);
                    
                }
            }
        } else if nome.starts_with("snap.") && nome.ends_with(".scope") {
            let pid = snap::pid(nome);
            if pid != 0 {
                pids.push(pid);
            }
        }
    }
    
    pids.extend(app::pid_desktop());
    pids.sort_unstable();
    pids.dedup();
    (pids, pids_jogos_steam)
    
}






fn maiuscula_inicial(texto: &str) -> String {
    let mut caracteres = texto.chars();

    match caracteres.next() {
        Some(primeiro) => primeiro.to_uppercase().chain(caracteres).collect(),
        None => String::new(),
    }
}




#[tauri::command]
pub(crate) fn encerrar_app(pid: u32) -> Result<(), String> {
    if pid <= 1 {
        return Err("PID inválido.".to_string());
    }

    let saida = Command::new("/usr/bin/kill")
        .arg(pid.to_string())
        .output()
        .map_err(|erro| format!("Não foi possível executar kill: {erro}"))?;

    if saida.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&saida.stderr).trim().to_string())
    }
}





#[tauri::command]
pub(crate) fn processos(app: tauri::AppHandle){
    let pids = Arc::new(Mutex::new(filtro_pids()));
    let pids_thread = Arc::clone(&pids);
    let (tx, rx) = mpsc::channel();
    let mut start=0;
            let thread_att_pid = thread::spawn(move || {
                while let Ok(mensagem) = rx.recv() {
                    if mensagem == "start" && start == 0{
                        //println!("---------------------------------------------------------------");
                        start=1;
                        thread::sleep(Duration::from_secs(3));
                        *pids_thread.lock().unwrap() = filtro_pids();
                        start=0;
                    }
                }
            });
    let mut registros_gpu: HashMap<u64, (u64, Option<u64>, Instant)> = HashMap::new();
    loop{
        if !*MONITOR_PROCESSOS.lock().unwrap() {
            thread::sleep(Duration::from_millis(200));
            continue;
        }
        thread::sleep(Duration::from_secs(1));
        let mut monitor = MONITOR.get().unwrap().lock().unwrap();
        let quantidade_cpus = monitor.sistema.cpus().len().max(1) as f64;
        let mut quantidade = monitor.sistema.processes().values().count();
        

        
        monitor.sistema.refresh_processes_specifics(
            ProcessesToUpdate::All,
            true,
            ProcessRefreshKind::everything().without_tasks(),
        );


        let quantidade_atual = monitor.sistema.processes().len();
        if quantidade != quantidade_atual {
            quantidade = quantidade_atual;
            tx.send("start").unwrap();
        }

        let (mut pids_principais, pids_jogos_steam) =pids.lock().unwrap().clone();
        pids_principais.sort_unstable();
        pids_principais.dedup();
        let pids_principais2 = pids_principais.clone();
        let mut lista: Vec<DadosProcesso> = Vec::new();
        for pid in pids_principais {
            let Some(processo_principal) = monitor.sistema.process(sysinfo::Pid::from_u32(pid)) else {
                continue;
            };

            let mut ram_total = 0.0;
            let mut cpu_total = 0.0;
            let mut gpu_total = 0.0;
            let mut nome_app = corretor_nome(&processo_principal.name().to_string_lossy());
            let mut filho = false;
            gpu_total = gpu::gpu_pid(&registros_gpu, pid.into());
            registros_gpu = gpu::registrador(registros_gpu, pid.into());

           //println!("{}", gpu_total);
            for pid_processo in pids_da_arvore(pid) {
                if let Some(processo) = monitor.sistema.process(sysinfo::Pid::from_u32(pid_processo)) {
                    ram_total += processo.memory() as f64;
                    cpu_total += processo.cpu_usage() as f64;
                    if nome_app.to_string() == "bash"{
                        if nome_app.to_string() != processo.name().to_string_lossy().to_string() && filho == false{
                            nome_app=corretor_nome(&processo.name().to_string_lossy());
                            filho = true;
                        }
                    }
                }

            }
            let mut icone="".to_string();
            if resolver_icone(nome_app.to_string()) != ""{icone=resolver_icone(nome_app.to_string());}
            if snap::icone(pid) != ""{icone=snap::icone(pid);}


            if pids_jogos_steam.contains(&pid){

                //println!("STEAM PID: {} Nome {} Icone: {}", pid, steam::nome(pid), steam::icone(pid));
                lista.push(DadosProcesso {
                    icone: steam::icone(pid),
                    pid,
                    nome: steam::nome(pid),
                    ram: ram_total,
                    cpu: cpu_total / quantidade_cpus,
                    gpu: gpu_total,
            });
            }
            else{

            lista.push(DadosProcesso {
                icone: icone,
                pid,
                nome: maiuscula_inicial(&nome_app.to_string()),
                ram: ram_total,
                cpu: cpu_total / quantidade_cpus,
                gpu: gpu_total,
            });
        }}
        gpu::limpar_registros(registros_gpu.clone(), pids_principais2);
        if lista.is_empty(){
            lista.push(DadosProcesso {
                icone: "null".to_string(),
                pid: 0,
                nome: "null".to_string(),
                ram: 0.0,
                cpu: 0.0,
                gpu: 0.0,
            });
        }
        else{
            let mut lista_unica: Vec<DadosProcesso> = Vec::new();
            
            for processo in &lista {
                if let Some(atual) = lista_unica
                 .iter_mut()
                 .find(|atual| atual.nome == processo.nome)
                 {
                    if processo.gpu > atual.gpu {
                        *atual = processo.clone();
                    }
                } else {
                    lista_unica.push(processo.clone());
                }
            }
            lista = lista_unica;
        }

        let _ = app.emit("DadosMonitorProcessos", lista);

    }
}
