<p align="center"><img src="crates/app/assets/brand/routgenie.svg" width="96" alt="Logotipo do Routgenie Explorer"></p>

<h1 align="center">Routgenie Explorer</h1>

<p align="center"><b>Um explorador de arquivos para Windows, Mac e Linux.</b><br>
Renderizado pela GPU, escrito em Rust, um único exe pequeno.</p>

<p align="center">
  <a href="https://github.com/rwroutegenie/Routgenie-Explorer/releases"><img src="https://img.shields.io/github/v/release/rwroutegenie/Routgenie-Explorer?include_prereleases?label=version&color=c2410c" alt="Última versão"></a>
  <a href="https://github.com/rwroutegenie/Routgenie-Explorer/stargazers"><img src="https://img.shields.io/github/stars/rwroutegenie/Routgenie-Explorer?style=flat&label=stars&color=c2410c" alt="Estrelas no GitHub"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-c2410c" alt="Windows 10 e 11">
  <a href="README.md#macos"><img src="https://img.shields.io/badge/macOS-preview-c2410c" alt="macOS preview"></a>
  <a href="#prévia-para-linux"><img src="https://img.shields.io/badge/Linux-beta-c2410c" alt="Linux (beta)"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-c2410c" alt="AGPL-3.0"></a>
</p>

<p align="center"><a href="README.md">English</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <b>Português (Brasil)</b> · <a href="README.ru.md">Русский</a> · <a href="README.fr.md">Français</a> · <a href="README.ko.md">한국어</a></p>

<div align="center">

**Windows** · **macOS** · **Linux**

[Windows](https://github.com/rwroutegenie/Routgenie-Explorer/releases/latest) · [macOS (.dmg)](https://github.com/rwroutegenie/Routgenie-Explorer/releases/download/macos-latest/Routgenie-Explorer-macos-arm64.dmg) · [Linux](README.md#linux)

</div>

> [!NOTE]
> Routgenie Explorer is a fork of [Arke](https://github.com/Koimsurai/Arke) by Koimsurai (AGPL-3.0), extended
> to run on Windows, macOS and Linux. Windows and Linux builds come from the original project's
> [releases](https://github.com/Koimsurai/Arke/releases); macOS builds from this repository's
> [releases](https://github.com/rwroutegenie/Routgenie-Explorer/releases). Details: [README.md](README.md).

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>22 s</h3>para copiar 20.000 arquivos pequenos<br><sub>Explorador de Arquivos: 3½ min</sub></td>
    <td align="center" width="25%"><h3>0,2 s</h3>uma pasta de 20.000 arquivos para a Lixeira<br><sub>Explorador de Arquivos: 22 s</sub></td>
    <td align="center" width="25%"><h3>3 s</h3>para encontrar um arquivo em qualquer lugar do C:<br><sub>Explorador de Arquivos: nada após 90 s</sub></td>
    <td align="center" width="25%"><h3>0</h3>telemetria, contas<br>ou anúncios<br><sub>gratuito e de código aberto</sub></td>
  </tr>
</table>

## Por que o Routgenie Explorer

- **Ele continua respondendo.** Listagem, ordenação, miniaturas, pesquisa e operações com arquivos
  rodam fora da thread da interface. Um compartilhamento de rede offline ou uma pasta com 100.000
  arquivos não impede você de rolar, digitar ou trocar de guia.
- **Ele também é rápido com arquivos.** As cópias trabalham com vários arquivos ao mesmo tempo, e uma
  pasta inteira vai para a Lixeira de uma só vez, não importa quantos arquivos tenha.
- **Ele encontra qualquer coisa, na hora.** O Routgenie Explorer mantém um índice de nomes de arquivo dos seus
  discos locais, atualizado assim que você o abre.
- **Foi feito para várias pastas ao mesmo tempo.** Guias em uma barra lateral vertical, espaços de
  trabalho e dois painéis que navegam em sincronia ou comparam seus conteúdos.
- **É seguro para o seu sistema.** Nada muda no Windows a menos que você peça ([o que pode mudar e
  como é desfeito](docs/system-changes.md), em inglês). As extensões de shell de outros programas
  rodam em um processo separado, então uma extensão com defeito não derruba o Routgenie Explorer.

Se o Routgenie Explorer é útil para você, uma ⭐ no GitHub ajuda outras pessoas a encontrá-lo.

## Recursos

- **Pesquisa**: enquanto você digita, em uma pasta ou em todo o computador, com filtros de tipo,
  tamanho e data, e dentro de arquivos ([sintaxe de pesquisa](docs/search.md), em inglês).
- **Exibições**: Detalhes, Lista, ícones, colunas e Fotos. Cada pasta lembra a própria exibição,
  classificação, agrupamento e colunas.
- **Arquivos**: tarefas que você pode pausar uma a uma, desfazer e refazer, renomeação em lote e uma
  prateleira para reunir arquivos.
- **Locais**: compartilhamentos de rede que falham rápido quando estão offline e recebem muitos
  arquivos pequenos ao mesmo tempo, status do OneDrive, celulares, SFTP e WebDAV (experimental), e arquivos zip, 7z, tar e RAR.
- **Windows**: opcionalmente abre as pastas no lugar do Explorador de Arquivos, e scripts e
  lançadores podem se comunicar com ele ([integração](docs/integration.md), em inglês).
- **Teclado e leitores de tela**: tudo pode ser alcançado pelo teclado, todos os atalhos podem ser
  alterados ([guia de teclado](docs/keyboard.md), em inglês) e funciona com leitores de tela
  (verificado com o NVDA).

[Todos os recursos](docs/features.md) (em inglês) · [Changelog](CHANGELOG.md)

## Desempenho

Lado a lado, no mesmo PC e com os mesmos arquivos, cronometrado desde o aperto da tecla (os
cronômetros mostram segundos reais):

| | Routgenie Explorer 0.14 | Para comparação |
| --- | --- | --- |
| Copiar 20.011 arquivos (154 MB) para outra pasta | 22,2 s | Explorador de Arquivos: 208,1 s |
| Enviar uma pasta com 20.011 arquivos para a Lixeira | 0,2 s | Explorador de Arquivos: 22,0 s |
| Excluir permanentemente uma pasta com 20.011 arquivos (Shift+Delete) | 9,1 s | Explorador de Arquivos: 35,3 s |
| Mover 20.000 arquivos para outra pasta na mesma unidade | 33,6 s | Explorador de Arquivos: 82,1 s |
| Extrair 10.019 arquivos de um ZIP | 7,7 s | Explorador de Arquivos: 120,2 s |
| Copiar 2.050 arquivos pequenos para um compartilhamento de rede‡ | 21,8 s | Explorador de Arquivos: 85,5 s |
| Copiar um log de texto de 1 GB para um compartilhamento de rede‡ | 15,8 s | Explorador de Arquivos: 46,0 s |
| Encontrar um arquivo em qualquer lugar do C:\* | 3,4 s | Explorador de Arquivos: nenhum resultado após 90 s |
| Abrir uma pasta com 1.000.000 de arquivos† | 2,5 s, 319 MB | File Pilot 0.8.5: 3,1 s, 667 MB · Explorador de Arquivos: 5,7 s |
| Indexar do zero uma unidade ReFS (1,3 milhão de itens) | 10,2 s | Everything 1.4.1: 118 s |

Tudo em um único PC com antivírus gerenciado pela empresa, que deixa todos os programas mais lentos.
Só com o Microsoft Defender as diferenças são menores: [números de outro PC](docs/benchmarks.md#with-microsoft-defender-alone) (em inglês).<br>
\* Fora das pastas que o Windows Search indexa; dentro delas, o Explorador de Arquivos é muito mais
rápido.<br>
† A janela do Routgenie Explorer levou de 2 a 4 s para aparecer a cada inicialização enquanto o antivírus a
verificava. Da janela aparecendo até a lista completa: Routgenie Explorer 0,3 s, File Pilot 2,7 s, Explorador de
Arquivos 5,3 s.<br>
‡ Um compartilhamento do Windows em um notebook via Wi-Fi (cerca de 20 MB/s). O Routgenie Explorer copia vários
arquivos ao mesmo tempo e pede compressão SMB, que ajuda mais com texto; arquivos já compactados
ganham menos.<br>
[Como isso foi medido](docs/benchmarks.md) (em inglês)

## Instalação

Os dois downloads são o mesmo Routgenie Explorer, com os mesmos recursos e atualizações:

- **Instalador**: adiciona o Routgenie Explorer ao menu Iniciar e a Configurações › Aplicativos, para a sua conta
  sem aprovação de administrador ou para todos os usuários.
- **Portátil**: um único exe que roda de qualquer pasta. Configurações › Sobre e atualizações ›
  **Remover o Routgenie Explorer deste computador** o remove.

Com o [Scoop](https://scoop.sh), que também o mantém atualizado:

```bash
scoop bucket add routgenie https://github.com/Koimsurai/scoop-bucket
scoop install routgenie/routgenie
```

O Routgenie Explorer consulta o GitHub por uma nova versão cerca de uma vez por hora e só instala arquivos
assinados com a própria chave. Os exes não têm assinatura de código para o Windows, então o
SmartScreen pode pedir confirmação na primeira vez.

### Prévia para Linux

O Routgenie Explorer também roda no Linux, por enquanto como uma prévia que sai com as versões candidatas (RC): X11 e
Wayland, x86_64 e ARM64. Este comando o instala na sua pasta pessoal, sem root:

```bash
curl -fsSL https://github.com/rwroutegenie/Routgenie-Explorer/releases/latest/download/install.sh | sh
```

[Pacotes, distribuições e o que já funciona](https://github.com/rwroutegenie/Routgenie-Explorer/issues/65) (em inglês)

## Perguntas frequentes

<details>
<summary><b>A AGPL me afeta se eu apenas usar o Routgenie Explorer, em casa ou no trabalho?</b></summary>

Não. A licença só acrescenta obrigações quando você distribui um Routgenie Explorer modificado (ou o oferece por
uma rede); usá-lo, inclusive dentro de uma empresa, não traz nenhuma.

</details>

<details>
<summary><b>O que ele altera no meu sistema e como removo?</b></summary>

Nada, a menos que você peça. O instalador, o serviço de pesquisa opcional e a configuração opcional
"Abrir pastas no Routgenie Explorer" gravam no registro, e cada um é desfeito quando você o remove ou desativa.
[What Routgenie Explorer changes on your system](docs/system-changes.md) (em inglês) lista cada chave e cada
arquivo. Configurações › Sobre e atualizações › **Remover o Routgenie Explorer deste computador** remove tudo.

</details>

<details>
<summary><b>Por que o SmartScreen ou meu antivírus emite um aviso?</b></summary>

Os exes não têm assinatura de código, e um exe novo sem assinatura não tem reputação no SmartScreen.
Cada versão vem com somas de verificação SHA-256 e uma análise do VirusTotal,
`gh attestation verify routgenie-<version>.exe -R rwroutegenie/Routgenie-Explorer` confirma que um exe foi compilado pelo
fluxo de trabalho de versões deste repositório, e você também pode compilá-lo a partir do
código-fonte por conta própria.

Alguns antivírus bloqueiam cada nova versão até que você a permita. Se ele impedir a nova versão
depois de uma atualização, o Routgenie Explorer restaura a versão que você tinha e avisa; permita o `routgenie.exe` e
atualize de novo.

</details>

<details>
<summary><b>Haverá uma versão para Linux ou macOS?</b></summary>

Para Linux há uma [prévia](#prévia-para-linux). A de macOS vem depois: uma primeira pesquisa mostra que o
Routgenie Explorer pode rodar lá, mas ainda não há data
([situação atual](https://github.com/rwroutegenie/Routgenie-Explorer/discussions/1314)).

</details>

## O que o Routgenie Explorer não vai fazer

Esses pedidos aparecem com frequência e a resposta já está definida; [os motivos e o que usar no
lugar](docs/what-routgenie-wont-do.md) (em inglês).

- **Plugins que rodam dentro do Routgenie Explorer.** Outros programas trabalham com ele pela
  [API de integração](docs/integration.md) (em inglês).
- **Colocar código em outros programas por padrão.** Substituir as caixas de diálogo Abrir e Salvar
  deles exigiria isso; [situação atual](https://github.com/rwroutegenie/Routgenie-Explorer/discussions/1288).
- **Rodar como administrador por conta própria.** Só a operação que precisa disso pede.
- **Suporte especial para um único programa.**
- **O menu de contexto do próprio Windows** no lugar do menu do Routgenie Explorer. Os itens de outros programas também
  estão no menu do Routgenie Explorer, todos no primeiro nível se você preferir.
- **Acesso à rede que você não pediu**, nem telemetria.
- **Um navegador web** dentro do Routgenie Explorer.
- **Uma configuração para cada preferência**, nem **qualquer coisa que deixe o Routgenie Explorer mais lento**.
- **Pull requests**, até mais ou menos a versão 1.0.

## Feedback

**Configurações › Sobre e atualizações › Relatar um problema** preenche uma issue com as suas
versões, as principais configurações e as últimas linhas do log, sem os nomes de conta, computador,
servidor e arquivos. Também informa como o Routgenie Explorer está instalado (com os nomes de pastas ocultos) e
o uso de memória, os antivírus que a Segurança do Windows lista e se estão ativos, os filtros
antivírus do sistema de arquivos e, de cada unidade, o tipo, o sistema de arquivos, se é Dev Drive,
o bloqueio do BitLocker e o espaço livre (rótulos ocultos). Você vê o texto exato antes de enviar.
Se o Routgenie Explorer não iniciar, o log está em `%LOCALAPPDATA%\Routgenie Explorer\routgenie.log` (no Linux, `~/.local/state/routgenie/routgenie.log`). Ideias e
correções de texto também são bem-vindas como [issues](https://github.com/rwroutegenie/Routgenie-Explorer/issues).

## Apoiar o Routgenie Explorer

O Routgenie Explorer é gratuito e de código aberto, não tem versão paga, e todos os recursos são para todos. Se quiser
agradecer, você pode fazer isso pelo [Ko-fi](https://ko-fi.com/koimsurai) ou pelo
[爱发电 (Afdian)](https://afdian.com/a/koimsurai), que aceita WeChat Pay e Alipay. O dinheiro vai apenas para as ferramentas de IA usadas no desenvolvimento do Routgenie Explorer e para máquinas
de teste. Ele não desbloqueia nada, e não contribuir não é problema nenhum.

## Compilar a partir do código-fonte

Você precisa do Windows 10 ou 11, das ferramentas de build do MSVC e do rustup.

```bash
cargo routgenie                     # run
cargo nextest run --workspace  # tests
```

O [CONTRIBUTING.md](CONTRIBUTING.md) (em inglês) traz as convenções e o processo de lançamento, e o
[docs/architecture.md](docs/architecture.md) (em inglês) como o código está organizado.

## Política de assinatura de código

Free code signing provided by [SignPath.io](https://about.signpath.io/), certificate by
[SignPath Foundation](https://signpath.org/) (assinatura de código gratuita da SignPath.io,
certificado emitido pela SignPath Foundation). Commits, revisão e aprovação:
[Koimsurai](https://github.com/Koimsurai). Só são assinados os exe que o fluxo de publicação deste
repositório no GitHub Actions compila a partir de um commit com tag, e cada versão é aprovada
manualmente antes de ser assinada.

## Privacidade

O Routgenie Explorer não coleta nem envia nenhum dado sobre você ou seus arquivos. Ele só se conecta à internet
para consultar o GitHub por uma nova versão (pode ser desativado), para baixá-la e para acessar os
locais de rede que você mesmo abre ([detalhes](docs/system-changes.md#network-access), em inglês).

## Agradecimentos

O Routgenie Explorer é construído sobre o [GPUI](https://github.com/zed-industries/zed/tree/main/crates/gpui), o
framework de interface do editor Zed. A sintaxe de pesquisa segue o
[Everything](https://www.voidtools.com/), o visual deve muito ao aplicativo
[Files](https://files.community/), e a barra lateral de guias é uma homenagem ao navegador Arc.
Obrigado à comunidade [LINUX DO](https://linux.do).

O Routgenie Explorer foi o aplicativo indicado no [Windows Weekly 1013](https://twit.tv/shows/windows-weekly/episodes/1013)
e apareceu no [Thurrott](https://www.thurrott.com/windows/windows-11/344630/tip-get-this-free-rust-based-file-explorer-replacement),
no [Neowin](https://www.neowin.net/news/all-new-windows-11-file-explorer-shows-insane-speed-feats-vs-official-microsoft-app/),
no [Wccftech](https://wccftech.com/this-free-rust-based-windows-11-file-explorer-alternative-sends-20000-files-to-the-recycle-bin-in-just-0-2-seconds-over-200x-faster-than-microsofts-own/),
no [Mado no Mori](https://forest.watch.impress.co.jp/docs/review/2163895.html) (em japonês), no
[WinFuture](https://winfuture.de/news,163197.html) (em alemão), no
[IT-Connect](https://www.it-connect.fr/routgenie-alternative-explorateur-fichiers-windows/) (em francês) e no
[boletim semanal de tecnologia de Ruan Yifeng, edição 420](https://www.ruanyifeng.com/blog/2026/11/weekly-issue-420.html)
(em chinês). Está listado no [awesome-rust](https://github.com/rust-unofficial/awesome-rust), no
[awesome-gpui](https://github.com/zed-industries/awesome-gpui) e no
[AlternativeTo](https://alternativeto.net/software/routgenie/about/).

## O nome

Na mitologia grega, Routgenie Explorer é a irmã gêmea de Íris, deusa do arco-íris e mensageira dos deuses. No começo eu
queria chamá-lo de Iris: rápida, bonita e sempre levando coisas de um lugar para outro. Mas a Íris todo
mundo já conhece. Routgenie Explorer também tinha asas cintilantes, até ficar do lado dos titãs e Zeus tirá-las dela.
Há quem diga que ela é o segundo arco-íris, mais fraco, ao lado do da irmã; procure por ela na próxima
vez que vir um duplo. O nome também é uma homenagem ao navegador Arc.


## Licença

[AGPL-3.0](LICENSE). Os avisos de terceiros estão em [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md),
e os textos de licença das dependências em [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).

Copyright © 2026 Koimsurai ([NOTICE](NOTICE))
