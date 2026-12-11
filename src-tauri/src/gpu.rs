use std::{thread, time::Duration};

use tauri::Emitter;
use gfxinfo::{active_gpu};
use std::{fs};
use std::{collections::HashMap, time::Instant};
use std::collections::HashSet;
use crate::{
    modelos::{DadosGPU},
};
use crate::MONITOR_GPU;



pub(crate) fn monitorar_gpu(app: tauri::AppHandle){

    loop{
        if !*MONITOR_GPU.lock().unwrap() {
            thread::sleep(Duration::from_millis(200));
            continue;
        }
    thread::sleep(Duration::from_secs(1));

    let gpu = match active_gpu() {
        Ok(gpu) => gpu,
        Err(erro) => {
            eprintln!("Não foi possível obter a GPU: {erro}");
            return;
        }
    };

    let info = gpu.info();

    let mut dados_gpu = DadosGPU {
        fabricante: "Desconhecido".to_string(),
        modelo: "Desconhecido".to_string(),
        uso_percentual: 0,
        uso_percentual_memoria: 0,
        temperatura: 0.0,
        memoria_total: 0.0,
        memoria_usada: 0.0,
        memoria_restante: 0.0,
    };
    dados_gpu.fabricante=gpu.vendor().to_string();
    dados_gpu.modelo= gpu.model().to_string();

    dados_gpu.uso_percentual=info.load_pct() as u8;
    dados_gpu.temperatura=info.temperature() as f64 / 1000.0;

    dados_gpu.memoria_total=(info.total_vram() as f64).round();
    dados_gpu.memoria_usada=(info.used_vram() as f64).round();
    dados_gpu.memoria_restante=dados_gpu.memoria_total-dados_gpu.memoria_usada;
    dados_gpu.uso_percentual_memoria = 
    if dados_gpu.memoria_total > 0.0 {
        (dados_gpu.memoria_usada / dados_gpu.memoria_total * 100.0).round() as u8
    } else {0};

    let _ = app.emit("DadosMonitorGPU", dados_gpu);

}}


pub(crate) fn consultar_gpu()->DadosGPU{

    let mut dados_gpu = DadosGPU {
        fabricante: "".to_string(),
        modelo: "".to_string(),
        uso_percentual: 0,
        uso_percentual_memoria: 0,
        temperatura: 0.0,
        memoria_total: 0.0,
        memoria_usada: 0.0,
        memoria_restante: 0.0,
    };

    let gpu = match active_gpu() {
        Ok(gpu) => gpu,
        Err(erro) => {
            eprintln!("Não foi possível obter a GPU: {erro}");
            return dados_gpu;
        }
    };

    let info = gpu.info();

    dados_gpu.fabricante=gpu.vendor().to_string();
    dados_gpu.modelo= gpu.model().to_string();

    dados_gpu.uso_percentual=info.load_pct() as u8;
    dados_gpu.temperatura=info.temperature() as f64 / 1000.0;

    dados_gpu.memoria_total=(info.total_vram() as f64).round();
    dados_gpu.memoria_usada=(info.used_vram() as f64).round();
    dados_gpu.memoria_restante=dados_gpu.memoria_total-dados_gpu.memoria_usada;
    dados_gpu.uso_percentual_memoria = 
    if dados_gpu.memoria_total > 0.0 {
        (dados_gpu.memoria_usada / dados_gpu.memoria_total * 100.0).round() as u8
    } else {0};

    dados_gpu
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

pub (crate) fn ler_contador_gpu(pid: u64) -> u64 {
    let diretorio = format!("/proc/{pid}/fdinfo");

    let Ok(arquivos) = fs::read_dir(diretorio) else {return 0;};
    for resultado_entrada in arquivos {
        let Ok(entrada) = resultado_entrada else {
            continue;
        };
        let Ok(conteudo) = fs::read_to_string(entrada.path()) else {continue;};
        
        if let Some(linha) = conteudo
            .lines()
            .find(|linha| linha.starts_with("drm-engine-gfx:"))
            .and_then(|linha| linha.split_once(':'))
            .and_then(|(_, valor)| valor.split_whitespace().next())
        {return linha.parse::<u64>().unwrap_or(0);}
    }
    0
}

fn encontrar_pid_gpu(pid: u32) -> u64 {
    let p = pids_da_arvore(pid)
             .into_iter()
             .find(|&pid| ler_contador_gpu(pid.into()) > 0);
    match p {
        Some(pid) => { pid as u64},
        None => 0
    }
}

pub (crate) fn registrador(mut registros: HashMap<u64, (u64, Option<u64>, Instant)>, mut pid: u64)->HashMap<u64, (u64, Option<u64>, Instant)>{

    pid = encontrar_pid_gpu(pid.try_into().unwrap());

    match registros.get(&pid){
        Some(valor) => {
            if !valor.1.is_none() {
                if let Some(contador) = valor.1 {
                    registros.insert(pid, (contador, Some(ler_contador_gpu(pid)), Instant::now()));
                }
            }
            else{
                let v = valor.0;
                let t = valor.2;
                registros.insert(pid, (v, Some(ler_contador_gpu(pid)), t));                 
            }
        },
        None => {
            registros.insert(pid, (ler_contador_gpu(pid), None, Instant::now()));
        }
    }
registros
}

pub (crate) fn limpar_registros(mut registros: HashMap<u64, (u64, Option<u64>, Instant)>, pids: Vec<u32>)->HashMap<u64, (u64, Option<u64>, Instant)>{
    registros.retain(|pid, _| pids.contains(&(*pid as u32)));
    registros
}



pub (crate) fn gpu_pid(mut registro:&HashMap<u64, (u64, Option<u64>, Instant)>, mut pid: u64) -> f64{
     pid = encontrar_pid_gpu(pid.try_into().unwrap());
     if let Some(dados) = registro.get(&pid){
        if dados.1.unwrap_or(0) != 0 {
            let i = dados.2.elapsed().as_nanos() as f64;
            let diferenca = dados.1.unwrap_or(0).saturating_sub(dados.0);
            return format!("{:.1}", (diferenca as f64 / i as f64 * 100.0)).parse::<f64>().unwrap_or(0.0);        
        }
        else{return 0.0;}
    }
    0.0
}