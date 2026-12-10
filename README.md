# RPanel

[Português](README.md) | [English](README.en.md)

**Monitoramento de recursos e gerenciamento de processos para Linux.**

O RPanel é uma aplicação desktop desenvolvida para monitorar os recursos do sistema e gerenciar processos em execução. Oferece informações detalhadas sobre hardware, sistema operacional e utilização de recursos, reunidas em uma interface gráfica.

Desenvolvido com Rust, React e Tauri 2, o projeto busca oferecer uma ferramenta de monitoramento funcional e integrada ao ambiente Linux.

## Funcionalidades

### Monitoramento de recursos

- Monitoramento de CPU.
- Monitoramento de memória RAM e SWAP.
- Monitoramento de armazenamento.
- Monitoramento de rede.
- Monitoramento de GPU e VRAM, quando disponíveis.
- Monitoramento de temperatura.
- Gráficos para acompanhamento da utilização dos recursos.
- Indicador de conexão com a internet.

### Informações do sistema

- Informações sobre o sistema operacional.
- Modelo e fabricante da placa-mãe.
- Informações sobre o processador e a memória.
- Identificação do ambiente gráfico X11 ou Wayland.
- Informações de firmware.
- Listagem de discos e suas informações.
- Identificação do monitor e resolução de tela.
- Identificação do ambiente gráfico e endereço IP.
- Tempo de atividade do sistema.
- Data e horário.

### Gerenciamento de processos

- Listagem de processos e aplicativos em execução.
- Identificação de aplicativos e seus ícones.
- Monitoramento de consumo de CPU e memória.
- Informações de utilização de disco e rede.
- Monitoramento de consumo de GPU por processo, quando disponível.
- Gerenciamento de processos por meio de uma janela interativa.
- Possibilidade de finalizar processos.
- Identificação e gerenciamento de aplicativos iniciados automaticamente com a sessão do usuário.

### Integração com Steam

**Recurso experimental.**

- Mecanismos de identificação de jogos e processos relacionados à Steam.
- Integração com o módulo de gerenciamento de processos.

### Relatórios

- Geração de relatórios do sistema em PDF.
- Relatórios adaptados ao idioma selecionado no aplicativo.
- Inclusão de informações sobre hardware e sistema operacional.

### Internacionalização

O RPanel possui um sistema integrado de idiomas, com suporte a 14 opções:

- Português Brasileiro
- Inglês
- Espanhol
- Japonês
- Mandarim
- Russo
- Alemão
- Francês
- Italiano
- Tailandês
- Coreano
- Hindi
- Árabe
- Turco

## Compatibilidade

O RPanel foi desenvolvido para Linux e testado em diferentes distribuições e ambientes gráficos. A maioria dos testes foi realizada em máquinas virtuais.

| Distribuição | VM | Resultado |
|---|---|---|
| Ubuntu 26.04 | Não | Testado |
| Kubuntu 26 | Sim | Testado |
| Lubuntu 26 | Sim | Testado |
| Xubuntu 26 | Sim | Testado |
| Ubuntu MATE | Sim | Compatibilidade parcial |
| Linux Mint 22 MATE | Sim | Pendente |
| Linux Mint 22 Cinnamon | Sim | Compatível, com bugs na interface |
| Zorin OS | Sim | Testado |
| elementary OS | Sim | Testado |
| Pop!_OS | Sim | Testado |
| Debian 13 | Sim | Testado |
| Kali Linux | Sim | Testado |

A compatibilidade pode variar conforme a distribuição, o ambiente gráfico, os serviços de sessão e a configuração do sistema. Algumas funcionalidades também dependem da disponibilidade de informações fornecidas pelo kernel e pelos drivers de hardware.

## Tecnologias utilizadas

- **Rust:** processamento, monitoramento e integração com o sistema operacional.
- **React:** construção da interface gráfica.
- **Tauri 2:** estrutura e integração da aplicação desktop.
- **JavaScript, HTML e CSS:** desenvolvimento da interface.

## Instalação

Acesse a seção [Releases](https://github.com/BrunoBarelaFernandes/RPanel/releases) para encontrar as versões disponibilizadas do RPanel.

Baixe o pacote correspondente à sua distribuição Linux e realize a instalação conforme o formato disponibilizado.

## Visão do futuro

O RPanel continua em desenvolvimento. A versão 2.0.0 representa um avanço importante na implementação da proposta original do projeto, mas ainda existem funcionalidades e melhorias planejadas.

A versão **3.0.0** tem como objetivo ampliar ainda mais as capacidades do aplicativo, aprofundando os recursos de monitoramento, gerenciamento e análise do sistema.

Entre os objetivos futuros estão o aprimoramento dos gráficos de desempenho, a expansão das informações disponíveis sobre hardware e processos, novas possibilidades de integração com o sistema operacional e melhorias gerais na experiência de utilização.

## Desenvolvedor

**Bruno Barela Fernandes**

- GitHub: [BrunoBarelaFernandes](https://github.com/BrunoBarelaFernandes)
- Projeto: [RPanel](https://github.com/BrunoBarelaFernandes/RPanel)

## Versão atual

**2.0.0**
