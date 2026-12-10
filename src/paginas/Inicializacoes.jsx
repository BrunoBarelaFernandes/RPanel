import { useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { AppWindow, Pencil, Plus, Trash2 } from 'lucide-react';
import './Inicializacoes.css';

const formularioVazio = {
  nome: '',
  terminal: false,
  ativado: true,
  chamada: '',
  inicializacao: true,
};

function Inicializacoes({ labels, aplicativos = [] }) {
  const [listaAplicativos, setListaAplicativos] = useState(aplicativos);
  const [indiceSelecionado, setIndiceSelecionado] = useState(null);
  const [formularioAberto, setFormularioAberto] = useState(false);
  const [operacaoFormulario, setOperacaoFormulario] = useState('add');
  const [dadosFormulario, setDadosFormulario] = useState(formularioVazio);
  const [carregando, setCarregando] = useState(false);
  const [erro, setErro] = useState('');

  const aplicativoSelecionado =
    indiceSelecionado === null
      ? null
      : listaAplicativos[indiceSelecionado];

  async function executarOperacao(operacao, dados) {
    setCarregando(true);
    setErro('');

    try {
      await invoke('AppIni', {
        operacao,
        dados: [dados],
      });

      return true;
    } catch (erroInvoke) {
      setErro(String(erroInvoke));
      return false;
    } finally {
      setCarregando(false);
    }
  }

  function abrirFormularioAdicionar() {
    setOperacaoFormulario('add');
    setDadosFormulario({ ...formularioVazio });
    setErro('');
    setFormularioAberto(true);
  }

  function abrirFormularioEdicao() {
    if (!aplicativoSelecionado) return;

    setOperacaoFormulario('att');
    setDadosFormulario({
      ...formularioVazio,
      ...aplicativoSelecionado,
      chamada:
        aplicativoSelecionado.chamada ??
        aplicativoSelecionado.exec ??
        '',
      ativado:
        aplicativoSelecionado.ativado ??
        !aplicativoSelecionado.hidden,
      inicializacao: true,
    });
    setErro('');
    setFormularioAberto(true);
  }

  function atualizarCampo(campo, valor) {
    setDadosFormulario((atuais) => ({
      ...atuais,
      [campo]: valor,
    }));
  }

  async function salvarAplicativo(evento) {
    evento.preventDefault();

    const aplicativo = {
      nome: dadosFormulario.nome.trim(),
      terminal: dadosFormulario.terminal,
      ativado: dadosFormulario.ativado,
      chamada: dadosFormulario.chamada.trim(),
      inicializacao: true,
    };

    const concluido = await executarOperacao(
      operacaoFormulario,
      aplicativo,
    );

    if (!concluido) return;

    if (operacaoFormulario === 'add') {
      setListaAplicativos((atuais) => [...atuais, aplicativo]);
    } else {
      setListaAplicativos((atuais) =>
        atuais.map((item, indice) =>
          indice === indiceSelecionado ? aplicativo : item,
        ),
      );
    }

    setFormularioAberto(false);
    setIndiceSelecionado(null);
  }

  async function removerAplicativo() {
    if (!aplicativoSelecionado) return;

    const concluido = await executarOperacao(
      'del',
      aplicativoSelecionado,
    );

    if (!concluido) return;

    setListaAplicativos((atuais) =>
      atuais.filter((_, indice) => indice !== indiceSelecionado),
    );
    setIndiceSelecionado(null);
  }

  return (
    <main className="pagina-inicializacoes">
      <section
        className="inicializacoes-secao"
        aria-labelledby="inicializacoes-titulo"
      >
        <header className="inicializacoes-cabecalho">
          <div>
            <span className="inicializacoes-rotulo">
              {labels?.rotuloInicializacoes}
            </span>

            <h2 id="inicializacoes-titulo">
              {labels?.tituloInicializacoes}
            </h2>

            <p>{labels?.descricaoInicializacoes}</p>
          </div>

          <span className="inicializacoes-contagem">
            {listaAplicativos.length}{' '}
            {listaAplicativos.length === 1
              ? labels?.aplicativo
              : labels?.aplicativos}
          </span>
        </header>

        {erro && !formularioAberto && (
          <p className="inicializacoes-erro" role="alert">
            {erro}
          </p>
        )}

        <div className="inicializacoes-tabela-rolagem">
          <table className="inicializacoes-tabela">
            <thead>
              <tr>
                <th scope="col">{labels?.aplicativo}</th>
                <th scope="col">{labels?.chamada}</th>
                <th scope="col">{labels?.terminal}</th>
                <th scope="col">{labels?.ativado}</th>
              </tr>
            </thead>

            <tbody>
              {listaAplicativos.length === 0 ? (
                <tr>
                  <td className="inicializacoes-vazio" colSpan={4}>
                    {labels?.nenhumAplicativo}
                  </td>
                </tr>
              ) : (
                listaAplicativos.map((aplicativo, indice) => {
                  const selecionado = indice === indiceSelecionado;
                  const exec =
                    aplicativo.exec ?? aplicativo.chamada ?? '';
                  const ativado =
                    aplicativo.ativado ?? !aplicativo.hidden;

                  return (
                    <tr
                      key={`${indice}-${aplicativo.arquivo ?? aplicativo.nome}`}
                      className={
                        selecionado
                          ? 'inicializacao-linha inicializacao-linha--selecionada'
                          : 'inicializacao-linha'
                      }
                      onClick={() =>
                        setIndiceSelecionado(
                          selecionado ? null : indice,
                        )
                      }
                    >
                      <td>
                        <button
                          className="inicializacao-aplicativo"
                          type="button"
                          aria-pressed={selecionado}
                          onClick={() =>
                            setIndiceSelecionado(
                              selecionado ? null : indice,
                            )
                          }
                        >
                          <span className="inicializacao-icone">
                            <AppWindow size={17} aria-hidden="true" />
                          </span>

                          <span className="inicializacao-nome">
                            <strong>{aplicativo.nome}</strong>
                          </span>
                        </button>
                      </td>

                      <td className="inicializacao-chamada">
                        <code title={exec}>{exec}</code>
                      </td>

                      <td className="inicializacao-valor">
                        {aplicativo.terminal
                          ? labels?.sim
                          : labels?.nao}
                      </td>

                      <td className="inicializacao-valor">
                        {ativado
                          ? labels?.sim
                          : labels?.nao}
                      </td>
                    </tr>
                  );
                })
              )}
            </tbody>
          </table>
        </div>

        <footer className="inicializacoes-rodape">
          <span className="inicializacoes-selecao-info">
            {aplicativoSelecionado
              ? `${labels?.selecionado}: ${aplicativoSelecionado.nome}`
              : labels?.selecioneAplicativo}
          </span>

          <div className="inicializacoes-acoes">
            <button
              className="inicializacoes-botao-adicionar"
              type="button"
              onClick={abrirFormularioAdicionar}
            >
              <Plus size={15} aria-hidden="true" />
              <span>{labels?.adicionar}</span>
            </button>

            <button
              className="inicializacoes-botao-editar"
              type="button"
              disabled={!aplicativoSelecionado || carregando}
              onClick={abrirFormularioEdicao}
            >
              <Pencil size={14} aria-hidden="true" />
              <span>{labels?.editar}</span>
            </button>

            <button
              className="inicializacoes-botao-remover"
              type="button"
              disabled={!aplicativoSelecionado || carregando}
              onClick={removerAplicativo}
            >
              <Trash2 size={14} aria-hidden="true" />
              <span>{labels?.remover}</span>
            </button>
          </div>
        </footer>
      </section>

      {formularioAberto && (
        <div className="inicializacoes-modal-fundo">
          <form
            className="inicializacoes-modal"
            onSubmit={salvarAplicativo}
            aria-labelledby="inicializacoes-modal-titulo"
            role="dialog"
            aria-modal="true"
          >
            <h3 id="inicializacoes-modal-titulo">
              {operacaoFormulario === 'add'
                ? labels?.adicionarAplicativo
                : labels?.editarAplicativo}
            </h3>

            <label>
              <span>{labels?.nome}</span>
              <input
                autoFocus
                required
                value={dadosFormulario.nome}
                onChange={(evento) =>
                  atualizarCampo('nome', evento.target.value)
                }
              />
            </label>

            <label>
              <span>{labels?.chamada}</span>
              <input
                required
                value={dadosFormulario.chamada}
                onChange={(evento) =>
                  atualizarCampo('chamada', evento.target.value)
                }
              />
            </label>

            <label>
              <span>{labels?.executarTerminal}</span>
              <select
                value={String(dadosFormulario.terminal)}
                onChange={(evento) =>
                  atualizarCampo(
                    'terminal',
                    evento.target.value === 'true',
                  )
                }
              >
                <option value="true">{labels?.sim}</option>
                <option value="false">{labels?.nao}</option>
              </select>
            </label>

            <label>
              <span>{labels?.ativado}</span>
              <select
                value={String(dadosFormulario.ativado)}
                onChange={(evento) =>
                  atualizarCampo('ativado', evento.target.value === 'true')
                }
              >
                <option value="true">{labels?.sim}</option>
                <option value="false">{labels?.nao}</option>
              </select>
            </label>

            {erro && (
              <p className="inicializacoes-erro" role="alert">
                {erro}
              </p>
            )}

            <div className="inicializacoes-modal-acoes">
              <button
                className="inicializacoes-modal-cancelar"
                type="button"
                disabled={carregando}
                onClick={() => setFormularioAberto(false)}
              >
                {labels?.cancelar}
              </button>

              <button
                className="inicializacoes-modal-salvar"
                type="submit"
                disabled={carregando}
              >
                {carregando
                  ? labels?.salvando
                  : labels?.salvar}
              </button>
            </div>
          </form>
        </div>
      )}
    </main>
  );
}

export default Inicializacoes;