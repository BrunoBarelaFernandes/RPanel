import './CardRecursos.css';
import ProgressBar from './ProgressBar';
import ProgressBar2 from './ProgressBar2';
import RedeRecursos from './RedeRecursos';
import { Cpu, Thermometer, CircleAlert } from 'lucide-react';
import Grafico from './Graficos';




function CardRecursos({
  tipo = 0,
  ativado = true,
  icone: Icone = Cpu,
  titulo = "",
  infocard = "",
  temperatura = null,
  SWP = null,
  labelSWP="",
  valorSWP=0,
  download = 0,
  upload = 0,
  porcentagem = 0,
  label = "",
  info = "",
  historico = [],
  historico2 = [],
  labelTemperatura = "",
  labelDetalhes = "",
  labels,
  labelsAvisos,
}) {
  let opacity = 1;
  titulo = (titulo === null || titulo === "") ? labelsAvisos?.componenteSistema : titulo;
  infocard = (infocard === null || infocard.length === 0) ? labelsAvisos?.semInformacao : infocard;
  tipo = (tipo === null || tipo.length === 0) ? 0 : tipo;
  porcentagem = Number(porcentagem) || 0;
  const numero = Number(porcentagem);
  let valor = Number(porcentagem);
  if (valor >= 101) { valor = 100; }

  let cor = '#61dafb';
  if (valor >= 80) {
    cor = '#ff2222';
  } else if (valor >= 65) {
    cor = '#ff6822';
  } else if (valor >= 40) {
    cor = '#7842ff';
  } else {
    cor = '#61dafb';
  }
  if (!ativado || tipo === 0) {
    opacity = 0.5;
    cor = '#7d7d7ddb';
  }
  else {
    opacity = 1;
  }

  return (
    <article className="cartao-recurso" style={{ '--cor': cor, 'opacity': opacity }}>
      <div className="cartao-recurso-categoria">
        <Icone className="cartao-recurso-icone" aria-hidden="true" size={17} strokeWidth={1.8} />
        <span>{titulo}</span>
      </div>

      {tipo === 0 ? <div className="alerta_sem_modelo"><CircleAlert size={50} /><h2>{labelsAvisos?.semModeloDados}</h2></div> : ""}
      {tipo === "GeigerBar" ? <ProgressBar porcentagem={valor} label={label} info={info} /> : ''}
      {tipo === "GraficoRede" ?
        <>
          <RedeRecursos recebimento={download} envio={upload} labels={labels} />
          <Grafico historico={historico} cor="#61dafb" top={200} />
          <Grafico className="grarede" historico={historico2} cor="#a855f7" top={200} />
        </>
        : ''}
      {tipo != "GraficoRede" ? <Grafico className="graficoCard" historico={historico} cor={cor} top={190} /> : ''}
      <div className="br"></div>
      {temperatura ? <div className="cartao-recurso-rodape cartao-recurso-rodape-temperatura">
        <span className="cartao-recurso-rotulo-temperatura">
          <Thermometer aria-hidden="true" size={15} strokeWidth={1.8} />
          {labelTemperatura}
        </span>
        <ProgressBar2 porcentagem={temperatura/110*100} />

        <strong>{temperatura ?? '—'}{temperatura != null ? '\u00A0°C' : ''}</strong>
      </div> : ""}

      {SWP && labelSWP ? <div className="cartao-recurso-rodape cartao-recurso-rodape-swp">
        <span className="cartao-recurso-rotulo-swp">
          {labelSWP}

        </span>
        <ProgressBar2 porcentagem={valorSWP} />

        <strong>{SWP ? SWP : '—'}</strong>
      </div> : ""}


      <div className="cartao-recurso-rodape cartao-recurso-rodape-detalhes">
        <span>{labelDetalhes} </span>
        <strong>{infocard}</strong>
      </div>
    </article>
  );
}


export default CardRecursos;

