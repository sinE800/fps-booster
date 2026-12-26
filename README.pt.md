# FPS Booster

**O otimizador de jogos que mostra tudo o que faz.**

[![Última release](https://img.shields.io/github/v/release/sinE800/fps-booster?label=release&color=38bdf8)](https://github.com/sinE800/fps-booster/releases/latest)
[![CI](https://img.shields.io/github/actions/workflow/status/sinE800/fps-booster/ci.yml?branch=main&label=CI)](https://github.com/sinE800/fps-booster/actions/workflows/ci.yml)
[![Licença: MIT](https://img.shields.io/github/license/sinE800/fps-booster?color=34d399)](LICENSE)
![Windows 10/11 x64](https://img.shields.io/badge/platform-Windows%2010%2F11%20x64-0078D6)
![Sem telemetria](https://img.shields.io/badge/telemetry-none-34d399)

**Português** · [English](README.md) · [Français](README.fr.md) · [Español](README.es.md) · [Deutsch](README.de.md)

[![Transferir fps-booster-windows-x64.exe](https://img.shields.io/badge/Transferir-Windows%20x64%20.exe-16a34a?style=for-the-badge&logo=windows&logoColor=white)](https://github.com/sinE800/fps-booster/releases/latest/download/fps-booster-windows-x64.exe)

<img src="assets/icon_256.png" width="88" height="88" alt="Ícone do FPS Booster">

Uma pontuação de preparação transparente, um impulso automático quando o jogo inicia e a restauração exata de cada alteração — mesmo após um bloqueio. Portátil, código aberto (MIT), interface em 5 idiomas. Sem telemetria, sem alterações ao registo, sem fechar aplicações, sem FPS inventados.

Otimizador de desempenho para jogos em **Windows 10/11**, escrito em **Rust** com a API Win32 (`windows`) e uma interface **egui/eframe**.

> **Provas, não promessas.**

## Porquê outro otimizador de jogos?

A maioria dos otimizadores promete «mais FPS» e altera muita coisa por trás de um botão verde: fecha aplicações, para serviços, mexe em definições do sistema — e raramente mostra como desfazer. O FPS Booster aposta no oposto: **menos ações, todas explicadas, sempre reversíveis.**

| O que o FPS Booster garante | O que significa para si |
| --- | --- |
| **Uma pontuação que pode verificar** | O índice de preparação sobre 100 resulta de 5 critérios medidos. Cada ponto é explicado; nenhum número de FPS é inventado. |
| **Um plano antes do clique** | O cartão Otimizações lista o que vai mudar, e a barra de ação projeta apenas o ganho determinista de pontuação (+15 prioridade, +20 energia). |
| **Restauração exata** | Antes de cada alteração, a classe de prioridade de CPU e o plano de energia originais são guardados. RESTAURAR repõe-nos sem alterações. |
| **Recuperação após bloqueio** | O ponto de restauração é escrito antes da alteração. Se o FPS Booster ou o Windows for encerrado à força, a inicialização seguinte restaura automaticamente o estado original. |
| **Um impulso que fica no seu espaço** | Nenhuma aplicação é fechada ou suspensa, nenhuma chave do registo é alterada, sem prioridade Tempo real, sem contorno de anti-cheat, sem telemetria, sem acesso à rede. |
| **Configurar uma vez, impulsionar sempre** | O jogo alvo, as opções e o Auto-impulso são memorizados entre execuções. |
| **Código-fonte que pode auditar** | Licença MIT, compilado em público no GitHub Actions com dependências bloqueadas, soma de controlo SHA-256, atestação de proveniência da compilação e uma verificação de CI de que nenhuma biblioteca de rede entra na compilação Windows. |

**Provas, não promessas:** após cada impulso, o relatório mostra o que mudou, antes → depois. Quer uma prova da promessa de recuperação? Inicie um impulso, encerre o FPS Booster à força no Gestor de Tarefas e volte a abri-lo: o aviso de recuperação restaura o estado original.

### Novidades da v0.1.0

- **Configurar uma vez.** O jogo alvo, as opções e o Auto-impulso são guardados em `settings.txt` e restaurados na próxima execução.
- **Ver o plano.** Um painel «O que vai mudar» lista as operações exatas antes do clique, e a projeção de pontuação só conta critérios deterministas.
- **Uma identidade mais clara.** Ícone da aplicação no Explorador, barra de tarefas e janela, logótipo no cabeçalho, indicador em arco da pontuação, contraste WCAG AA nos botões principais.
- **Sempre à mão.** A barra IMPULSIONAR/RESTAURAR fica visível durante a deslocação. `Ctrl+B` impulsiona, `Ctrl+R` restaura, `F5` atualiza.
- **Mais acessível.** A janela principal expõe os seus controlos ao Windows UI Automation através do AccessKit (ainda não verificado com um leitor de ecrã).

## Funcionalidades

| Recurso | FPS Booster v0.1.0 |
| --- | --- |
| **Pontuação de preparação transparente** | Pontuação de 100 calculada a partir de 5 critérios medidos (jogo em execução, prioridade de CPU, plano de energia, memória disponível, número de processos). Nenhum FPS inventado: cada ponto é explicado. |
| **Plano antes do impulso** | Um painel compacto lista o que vai mudar (prioridade de CPU, plano de energia, limpeza de RAM) e a barra de ação mostra o ganho determinista projetado. |
| **Auto-impulso (sentinela)** | Escolha o jogo uma vez. O FPS Booster monitoriza-o, aplica o impulso assim que inicia e restaura assim que fecha. |
| **Preferências memorizadas** | O jogo alvo, as caixas de opções e o Auto-impulso são guardados localmente (`settings.txt`) e restaurados na próxima execução. |
| **Restauração exata** | A classe de prioridade de CPU original (Idle, Abaixo do normal, Normal ou Acima do normal) e o plano de energia ativo original são guardados antes do impulso e repostos sem alterações. |
| **Recuperação após encerramento forçado** | O registo de sessão é escrito antes de cada alteração. Se a aplicação for encerrada à força, falhar ou houver corte de energia, o estado original é restaurado automaticamente na inicialização seguinte. |
| **Relatório de sessão quantificado** | Após cada impulso: alvo, pontuação antes/depois, classe de prioridade, plano de energia, working set reduzido e memória disponível. Um clique copia o relatório para a área de transferência. |
| **Interface em 5 idiomas** | Inglês, francês, espanhol, alemão e português. Detetado a partir do Windows, alterável no cabeçalho e memorizado entre execuções. |
| **Concebido para uso diário** | Ícone da aplicação, logótipo no cabeçalho, indicador em arco, barra de ação sempre visível, atalhos Ctrl+B / Ctrl+R / F5, exposição ao Windows UI Automation através do AccessKit. |
| **Segurança desde a conceção** | Nenhum processo é fechado, nenhuma alteração ao registo, nenhum modo Tempo real, nenhum contorno de anti-cheat. |

## Download e verificação

O executável Windows x64 é compilado nativamente (MSVC) pelo GitHub Actions e publicado em [Releases](https://github.com/sinE800/fps-booster/releases/latest):

- [fps-booster-windows-x64.exe](https://github.com/sinE800/fps-booster/releases/latest/download/fps-booster-windows-x64.exe) — aplicação portátil;
- [SHA256SUMS.txt](https://github.com/sinE800/fps-booster/releases/latest/download/SHA256SUMS.txt) — soma de controlo SHA-256.

```powershell
# 1. Check the checksum (compare with SHA256SUMS.txt)
Get-FileHash .\fps-booster-windows-x64.exe -Algorithm SHA256
certutil -hashfile .\fps-booster-windows-x64.exe SHA256

# 2. Check the build provenance (GitHub CLI 2.50 or newer)
gh attestation verify .\fps-booster-windows-x64.exe --repo sinE800/fps-booster
```

1. Descarregue `fps-booster-windows-x64.exe`.
2. Faça duplo clique no ficheiro e aceite o pedido UAC (administrador).
3. Selecione o processo do jogo, marque as opções e clique em **IMPULSIONAR** (BOOST).
4. Para o modo sentinela, marque **Auto-impulso (sentinela)**: o impulso começa sozinho na inicialização seguinte do jogo.

O binário não está assinado digitalmente: o Windows SmartScreen pode mostrar um aviso (“Mais informações” → “Executar mesmo assim”). A soma de controlo e a atestação de proveniência permitem confirmar que o ficheiro foi compilado pelo fluxo de publicação deste repositório.

As dependências estão bloqueadas em `Cargo.lock`, mas uma recompilação não é garantidamente idêntica byte a byte. A referência de confiança é a soma de controlo SHA-256 publicada e a atestação de proveniência.

Para publicar uma nova versão, aumente `version` em `Cargo.toml`, envie uma etiqueta (tag) `v*` ou execute o fluxo **Windows Release** no separador Actions em `main`. O fluxo recusa uma etiqueta que não corresponda a `Cargo.toml`, uma execução manual fora de `main` e qualquer execução quando a versão já existe; as notas de versão vêm da secção correspondente de `CHANGELOG.md`. Primeiro executa a formatação, o lint e os testes, depois compila o executável, calcula a soma de controlo, atesta a proveniência da compilação e cria a Release.

## Confiança e verificação

As Releases do GitHub de `sinE800/fps-booster` são o único canal oficial de transferência. Existem outros projetos com o mesmo nome que não estão relacionados com este repositório.

| Afirmação | Como pode verificá-la |
| --- | --- |
| Código aberto ao abrigo da MIT | Leia `src/` e [LICENSE](LICENSE). |
| Compilado pelo fluxo de trabalho deste repositório | Execute `gh attestation verify` e compare a soma SHA-256 com `SHA256SUMS.txt` (ver acima). |
| Sem acesso à rede | A aplicação não usa nenhuma biblioteca de rede; a CI lista a árvore de dependências Windows (`cargo tree`) e falha se aparecer uma biblioteca HTTP/TLS/socket. |
| Apenas dados locais | [PRIVACY.md](PRIVACY.md) lista os pequenos ficheiros de texto em `%LOCALAPPDATA%\FPSBooster`. |
| Sem alterações ao registo, sem processos fechados, sem prioridade Tempo real, sem contorno de anti-cheat | As garantias estão descritas abaixo; as chamadas Win32 e o que nunca é chamado estão listados em [SECURITY.md](SECURITY.md). |
| Sem assinatura de código | O binário não está assinado: o SmartScreen pode avisar. Não há certificado para verificar. |

## Como o FPS Booster se compara

Verificado em dezembro de 2026 nas páginas dos fornecedores e na documentação pública. «Não documentado» significa que não foi encontrada nenhuma garantia pública — não prova que a funcionalidade não exista. Os fornecedores mudam funcionalidades e preços: verifique antes de escolher.

| | FPS Booster v0.1.0 | Process Lasso | Razer Cortex | Smart Game Booster | Wise Game Booster | ISLC |
| --- | --- | --- | --- | --- | --- | --- |
| Licença / preço | Gratuito, MIT (código aberto) | Gratuito para uso doméstico; Pro com pagamento único | Gratuito (código fechado) | Nível gratuito; níveis VIP/SVIP pagos | Gratuito (código fechado) | Gratuito (código fechado) |
| Código aberto | Sim | Não | Não | Não | Não | Não |
| Função principal | Impulso restrito e reversível + pontuação transparente | Regras de CPU por processo, afinidades, ProBalance | Impulso automático de jogos, lançador, clips | Otimização tudo-em-um, controladores, ferramentas de rede | Limpeza num clique: fecha aplicações, para serviços | Limpa a lista de espera (standby) |
| Fecha ou suspende aplicações em segundo plano | Nunca | Não | Sim (para processos não essenciais durante o jogo) | Sim (funcionalidade premium) | Sim | Não |
| Impulso automático ao iniciar o jogo | Sim (jogo alvo; restaura ao fechar) | Regras por processo + ProBalance (sempre ativo) | Sim (auto-boost ao iniciar o jogo) | Não documentado | Não | Funciona continuamente com limiares |
| Pontuação de 100 com explicações | Sim (5 critérios medidos) | Não | Não | Não | Não | Não |
| Restauração exata da classe de prioridade e do plano de energia originais | Sim, guardados antes da alteração | Não documentado | Restauração automática no fim do jogo (detalhes não documentados) | Não documentado | Não documentado | Não aplicável |
| Recuperação na inicialização seguinte após bloqueio ou encerramento forçado | Sim (registo de escrita antecipada) | Não documentado | Não documentado | Não documentado | Não documentado | Não aplicável |

### Que ferramenta para que tarefa

- **Afinidade de CPU por processo, regras de prioridade e ProBalance:** Process Lasso.
- **Lançador de jogos, paragem automática de aplicações em segundo plano e clips:** Razer Cortex.
- **Suite tudo-em-um com atualizações de controladores e ferramentas de rede:** Smart Game Booster (níveis pagos).
- **Limpeza da lista de espera (standby):** ISLC.
- **Uma ferramenta pequena e auditável que avalia a preparação, mostra o seu plano, impulsiona automaticamente o jogo alvo e devolve exatamente o que alterou:** FPS Booster.

O FPS Booster nunca fecha aplicações nem altera o registo, e restaura apenas as suas próprias alterações. Muitos jogadores podem usá-lo em conjunto com as ferramentas acima.

Fontes: [Razer Cortex Booster](https://www.razer.com/cortex/booster), [Process Lasso free vs Pro](https://processlasso.org/help/free-vs-pro), [Smart Game Booster manual](https://www.itopsoftware.com/user-manual/sgb), [Wise Game Booster](https://www.wisecleaner.com/wise-game-booster.html), [Wagnardsoft ISLC](https://www.wagnardsoft.com/).

---

## Idiomas da interface

A interface, os registos, as mensagens de erro, as dicas de preparação, os nomes dos planos de energia, o relatório de sessão e o relatório copiado estão disponíveis em:

- **English** (`en`)
- **Français** (`fr`)
- **Español** (`es`)
- **Deutsch** (`de`)
- **Português** (`pt`)

Como funciona:

- Na primeira execução, o FPS Booster lê o idioma de apresentação do Windows (`GetUserDefaultUILanguage`); os idiomas não suportados usam o inglês.
- Altere o idioma a qualquer momento com o seletor junto à versão, no cabeçalho. Os rótulos, a pontuação de preparação, o relatório do último impulso, as etiquetas de estado ativo e o aviso de recuperação são atualizados de imediato. As linhas de registo já escritas mantêm-se como foram registadas. Uma linha no registo confirma a alteração.
- A escolha é guardada em `%LOCALAPPDATA%\FPSBooster\language.txt` e restaurada na execução seguinte. Se a preferência não puder ser guardada, é registado um aviso em vez de falhar em silêncio.
- A documentação no GitHub está disponível em inglês ([README.md](README.md)) e nos outros quatro idiomas: [Français](README.fr.md), [Español](README.es.md), [Deutsch](README.de.md) e português (este ficheiro).

---

## Como funcionam as otimizações

### Pontuação de preparação (`src/optimizer/diagnostic.rs`)

O cartão **Pontuação de preparação** mostra uma classificação de **100 pontos** e cinco indicadores detalhados:

| Critério | Pontos máx. | Escala |
| --- | ---: | --- |
| Jogo alvo em execução | 25 | 25 se pelo menos um processo do jogo alvo estiver ativo |
| Prioridade de CPU do jogo | 15 | 15 se o jogo alvo estiver em `HIGH_PRIORITY_CLASS` (0 sem alvo em execução ou para um jogo anti-cheat listado) |
| Plano de energia | 20 | 20 se “Alto desempenho” ou “Desempenho máximo” estiver ativo |
| Memória disponível | 25 | 25 a partir de 50 % livre, 18 a partir de 35 %, 10 a partir de 20 %, caso contrário 3; 0 se a memória não puder ser lida |
| Número de processos | 15 | 15 de 1 a 120 processos, 10 até 180, 5 até 260, caso contrário 2; 0 se a lista estiver vazia |

- As dicas ordenadas por ganho potencial explicam o que fazer para melhorar a pontuação; são mostradas as quatro melhores.
- A memória física é lida com `GlobalMemoryStatusEx` e o plano de energia ativo com `PowerGetActiveScheme`.
- A prioridade de CPU é lida a partir da lista de processos já recolhida: não há recolha adicional durante uma atualização nem durante um ciclo do Auto-impulso.
- A pontuação é um indicador do estado do sistema. Não é uma medição de FPS dentro do jogo e não garante ganho de FPS.
- Um jogo protegido por Vanguard ou Easy Anti-Cheat é sinalizado: a prioridade de CPU não é forçada e nenhum contorno é tentado.

### Prioridade de CPU (`src/optimizer/process.rs`)

- Os processos são listados com `CreateToolhelp32Snapshot`, `Process32FirstW` e `Process32NextW`.
- `set_high_priority("game.exe")` aplica **`HIGH_PRIORITY_CLASS`**. Um processo que já esteja em prioridade Alta ou Tempo real não é alterado (nunca é baixado).
- Os jogos protegidos conhecidos (Vanguard, Easy Anti-Cheat) são recusados **antes** de qualquer processo ser aberto. Os componentes anti-cheat conhecidos (`vgc.exe`, `EasyAntiCheat.exe`, etc.) são recusados antes de qualquer chamada.
- Após `OpenProcess`, o nome do executável é verificado novamente com `QueryFullProcessImageNameW`: se o Windows reutilizou o PID para outro processo, esse processo é ignorado.
- A classe de prioridade original (Idle, Abaixo do normal, Normal ou Acima do normal) é guardada no registo de sessão e restaurada por **RESTAURAR** (RESTORE), ao fechar ou durante a recuperação. Se a classe for desconhecida, a restauração usa `NORMAL_PRIORITY_CLASS`.
- **`REALTIME_PRIORITY_CLASS` nunca é usado**: nenhuma função pública permite pedi-lo ou restaurá-lo.
- Os identificadores Win32 são fechados automaticamente (`OwnedHandle`, RAII).
- Em `ERROR_ACCESS_DENIED` (código 5), o software não tenta nenhum contorno: a recusa é classificada e comunicada.
- A pontuação de preparação e a sentinela reutilizam uma única recolha de processos por ciclo.

### Energia (`src/optimizer/power.rs`)

- O plano de energia ativo é lido com `PowerGetActiveScheme` **antes** de qualquer alteração. Se não puder ser lido, a alteração é recusada (sem impulso sem ponto de restauração).
- `best_performance_plan()` lista os planos instalados (`PowerEnumerate`) e depois escolhe:
  1. **Alto desempenho** (`8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c`) se estiver instalado;
  2. caso contrário **Desempenho máximo** (`e9a42b02-d5df-448d-aa00-03f14749eb61`) se estiver instalado;
  3. caso contrário devolve um erro claro (`PowerPlanUnavailable`).
- Se o plano de desempenho já estiver ativo, nada é alterado, nada é contado como aplicado e o plano não passa a ser “propriedade” do FPS Booster.
- Caso contrário, o GUID original é escrito no registo de sessão antes da ativação; depois **RESTAURAR**, o fecho ou a recuperação reativa exatamente esse plano (mesmo um plano personalizado). Os registos de sessão antigos sem GUID usam **Equilibrado** como alternativa.
- O software não cria, duplica nem elimina planos.

> Em alguns portáteis (Modern Standby), “Alto desempenho” não é oferecido. Pode criar “Desempenho máximo” uma vez com `powercfg -duplicatescheme e9a42b02-d5df-448d-aa00-03f14749eb61` e reiniciar o FPS Booster.

### Limpeza de memória (`src/optimizer/memory.rs`)

- `clean_background_memory(exclude_exe)` reduz o working set dos processos em segundo plano com **`EmptyWorkingSet`**, sem nunca fechar um processo.
- Só são reduzidos os processos com pelo menos **64 MiB** de working set: abaixo disso não há ganho mensurável.
- São sempre ignorados: o jogo alvo, o próprio FPS Booster, processos críticos do sistema (`System`, `Registry`, `csrss.exe`, `lsass.exe`, `dwm.exe`, etc.), shells interativos (`explorer.exe`, `StartMenuExperienceHost.exe`, `ShellExperienceHost.exe`, `SearchHost.exe`, `ApplicationFrameHost.exe`) e componentes anti-cheat.
- O nome do executável é verificado depois de abrir cada processo (reutilização de PID).
- **O ganho é uma estimativa.** O valor apresentado é a soma das reduções de working set medidas antes/depois com `GetProcessMemoryInfo`. As páginas partilhadas podem ser contadas em vários processos e o Windows pode recarregar páginas da lista de espera (standby) ou do ficheiro de paginação. O relatório mostra também a **memória física disponível antes → depois** (`GlobalMemoryStatusEx`), que pode confirmar no Gestor de Tarefas.
- Os acessos negados são contados; os outros processos acessíveis são tratados normalmente. Só é devolvido um erro quando nada pôde ser reduzido, alguns acessos foram negados e nenhum processo foi ignorado por ser pequeno.

### Recuperação após encerramento forçado (`src/optimizer/session.rs`)

- O estado mínimo é escrito **antes** de cada alteração (write-ahead) em `%LOCALAPPDATA%\FPSBooster\session.txt`. Se o registo não puder ser escrito, a otimização é ignorada: nenhuma alteração é feita sem ponto de restauração.
- O ficheiro contém apenas: versão, nome do processo alvo, classe de prioridade anterior, indicador de energia ativa e o GUID do plano de energia original. O formato atual é a versão 2; os registos da versão 1 continuam a ser lidos.
- As escritas são atómicas: um ficheiro temporário na mesma pasta, `sync_all` e depois renomeação. Links simbólicos e pontos de análise (reparse points) são recusados para a pasta e para o ficheiro. A pasta de dados é obtida com `SHGetKnownFolderPath(FOLDERID_LocalAppData)`; não há alternativa para `%TEMP%`.
- Após uma restauração completa, o ficheiro é eliminado.
- **Na inicialização seguinte após um encerramento forçado** (Gestor de Tarefas, falha, corte de energia), o FPS Booster deteta o ficheiro e:
  1. reativa o plano de energia original;
  2. restaura a classe de prioridade original se o alvo ainda estiver em execução (caso contrário, a prioridade é considerada restaurada);
  3. mostra o aviso de recuperação e regista a operação;
  4. elimina o ficheiro se tudo correu bem. Em caso de falha parcial, o ficheiro é mantido para nova tentativa na inicialização seguinte e o aviso é mostrado como alerta.
- Um ficheiro ilegível, demasiado grande ou de uma versão não suportada **não é eliminado**: é renomeado para `session.bad` (ou `session.bad.<timestamp>` se esse nome já existir) e é mostrado um aviso. Não é feita nenhuma restauração automática a partir de um ficheiro inválido.
- O ficheiro fica local na máquina e nunca é enviado pela rede.

### Relatório do último impulso

- Após cada impulso, um cartão **Relatório do último impulso** resume: alvo, pontuação de preparação antes → depois, prioridade de CPU, plano de energia (com o plano anterior), working set reduzido com a memória disponível antes → depois; aparece uma linha de resultado quando nada foi aplicado.
- O relatório é construído a partir de dados neutros, pelo que a mudança de idioma o volta a apresentar; a próxima **Copiar relatório** usa o novo idioma.
- O botão **Copiar relatório** coloca texto partilhável na área de transferência. **Ocultar** fecha o cartão; **Mostrar relatório** (Show report) volta a mostrá-lo. O relatório cobre apenas o último impulso (RESTAURAR não cria um).
- O relatório indica as garantias: nenhum processo fechado, nenhuma alteração ao registo, restauração exata disponível.

### Predefinições

Quatro botões preenchem as caixas de seleção com um clique:

- **Competitivo**: prioridade de CPU + plano de energia + limpeza de RAM;
- **CPU + RAM**: prioridade de CPU + limpeza de RAM, sem alterar o plano de energia;
- **Somente energia**: apenas plano de energia de alto desempenho;
- **Somente RAM**: apenas redução do working set.

As opções ficam bloqueadas durante uma operação e enquanto um impulso estiver ativo, para evitar qualquer estado incoerente.

### Preferências memorizadas (`src/settings.rs`)

- O jogo alvo, as três caixas de opções e o Auto-impulso são guardados em `%LOCALAPPDATA%\FPSBooster\settings.txt` (formato `key=value`, `version=1`).
- O ficheiro é lido com um limite de 1 KiB e escrito atomicamente (ficheiro temporário, `sync_all`, mudança de nome) através do mesmo armazenamento seguro que o registo de sessão; ligações e pontos de análise são recusados.
- Uma versão ausente ou não suportada dá os valores predefinidos (prioridade de CPU, plano de energia e limpeza de RAM marcados; Auto-impulso desativado). Os valores inválidos são ignorados e um alvo guardado é validado como qualquer nome de processo.
- Se o ficheiro não puder ser escrito, é registado um aviso e a aplicação mantém as escolhas da sessão atual.
- Apenas as preferências são guardadas: o estado ativo do impulso fica em `session.txt`, que controla a restauração exata.

### Pré-visualização do plano e pontuação projetada

- Em repouso, o cartão Otimizações mostra **O que vai mudar**: prioridade de CPU (`alvo → prioridade alta`, já alta, ou ignorada para um jogo protegido), plano de energia (mudança, já otimizado, ou ignorado quando não há nenhum plano de alto desempenho instalado) e limpeza de RAM (estimativa, sem fechar aplicações).
- A barra de ação mostra **Depois do impulso: X / 100 pontos (+N)** apenas para critérios deterministas: `+15` quando o jogo alvo está em execução, não está protegido e não tem já prioridade alta, e `+20` quando há um plano de alto desempenho instalado e inativo. Os pontos de memória e de número de processos nunca são projetados.
- Atalhos de teclado: `Ctrl+B` impulsiona, `Ctrl+R` restaura, `F5` atualiza. São ignorados enquanto um campo de texto tem o foco ou decorre uma operação. Passar o rato sobre um botão IMPULSIONAR desativado explica o que falta.

---

## Utilização

### Impulso manual

1. Inicie o jogo.
2. Inicie o FPS Booster e aceite o pedido UAC.
3. No cabeçalho, escolha o idioma se necessário.
4. Encontre e selecione o processo do jogo (por exemplo `cs2.exe`). Use **Sem alvo** (No target) para limpar a seleção.
5. Marque as otimizações pretendidas (ou clique numa predefinição). O painel «O que vai mudar» e a pontuação projetada são atualizados; clique em **IMPULSIONAR** (BOOST) ou prima `Ctrl+B`.
6. Leia a pontuação de preparação e o relatório do último impulso: cada passo mostra `OK` ou `ERRO` no registo.
7. Clique em **RESTAURAR** (RESTORE) ou prima `Ctrl+R`, ou feche a aplicação para voltar à classe de prioridade e ao plano de energia originais.

### Impulso automático (sentinela)

1. Selecione o jogo alvo e marque as opções pretendidas.
2. Marque **Auto-impulso (sentinela)**. O registo confirma a monitorização. O alvo, as opções e o Auto-impulso são guardados e restaurados na próxima execução.
3. Inicie o jogo: o impulso é aplicado automaticamente.
4. Feche o jogo: o FPS Booster restaura automaticamente a classe de prioridade e o plano de energia originais.
5. Para parar a monitorização, restaure se necessário e desmarque o Auto-impulso.

O Auto-impulso consulta a lista de processos a cada 1,2 s aproximadamente apenas quando a caixa está marcada. É feita uma tentativa por cada início do jogo: uma falha (por exemplo anti-cheat) não entra em ciclo.

---

## Segurança, privacidade e limites

- **Sem contorno de anti-cheat.** Um acesso negado é registado, não forçado. As listas de jogos protegidos por Vanguard/Easy Anti-Cheat **não são exaustivas**; apenas melhoram as mensagens de erro e a recusa antecipada. Um jogo não listado continua protegido da mesma forma: a recusa de acesso é simplesmente comunicada sem nome de anti-cheat.
- **Sem modo Tempo real, sem fecho de processos, sem alteração ao registo.**
- A limpeza de RAM é uma ação pontual: o Windows recarrega páginas conforme necessário. Processos críticos do sistema, shells interativos e o jogo alvo nunca são tocados. O valor apresentado é uma estimativa do working set; consulte a memória disponível antes → depois para obter um valor verificável.
- O plano de energia e a classe de prioridade de CPU são restaurados ao fechar normalmente. Após um encerramento forçado, o registo de sessão restaura-os automaticamente na inicialização seguinte. Se essa inicialização não acontecer, o plano de alto desempenho pode permanecer ativo entretanto: também pode definir “Equilibrado” manualmente no Windows.
- Se o plano de energia original tiver sido eliminado entretanto, a restauração falha de forma limpa, o registo de sessão é mantido e o aviso de recuperação comunica a falha.
- Se uma restauração de prioridade for recusada de forma persistente (acesso negado), o alvo deixa de ser seguido e um aviso explica que o processo mantém a prioridade atual até fechar. Isto evita que RESTAURAR fique bloqueado.
- A pontuação de preparação é um indicador do estado do sistema (alvo, prioridade, energia, memória, processos). Não é uma medição de FPS dentro do jogo e não garante ganho de FPS.
- **Ficheiros locais:** `%LOCALAPPDATA%\FPSBooster\session.txt` contém o nome do processo alvo, a classe de prioridade anterior e o GUID do plano de energia; `language.txt` contém o código de idioma de duas letras; `settings.txt` contém o jogo alvo, as caixas de opções e o indicador de Auto-impulso. Nenhum destes ficheiros está cifrado nem assinado. Editar `session.txt` só pode pedir ações que a aplicação já realiza como administrador (uma classe de prioridade abaixo de Alta, uma mudança de plano de energia); editar `settings.txt` só pré-seleciona opções. Todos os ficheiros são recriados em segurança; os registos de sessão inválidos são colocados em quarentena como `session.bad`. Ver [PRIVACY.md](PRIVACY.md).
- **Sem telemetria, sem acesso à rede.**

### Limites de acessibilidade

- A janela principal está exposta ao **Windows UI Automation através do AccessKit** (a funcionalidade `accesskit` do eframe): os leitores de ecrã podem descobrir os seus rótulos e controlos. Isto **ainda não foi verificado com o Narrador nem o NVDA**; os relatos são bem-vindos.
- Os botões IMPULSIONAR e RESTAURAR usam fundos verde-escuro/laranja com texto branco (contraste ≈ 5:1, WCAG AA). O texto informativo usa 13 px ou mais; o botão IMPULSIONAR desativado é cinzento com texto cinzento em vez de verde vivo.
- O tema é apenas escuro; não há tema claro nem tema de alto contraste.
- Teclado: Tab move-se entre widgets, Enter/Espaço ativa-os; `Ctrl+B`, `Ctrl+R` e `F5` acionam impulso, restauração e atualização. A navegação completa por teclado e os contornos de foco não foram concebidos à medida.

---

## Compilação e testes

Requisitos: Rust **1.95 ou mais recente** (a MSRV do projeto, também exigida pelo eframe 0.38.1) e, no Windows, as ferramentas de compilação MSVC (Visual Studio Build Tools com o Windows SDK).

```powershell
cargo fmt --all --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo run --locked --release
```

O executável é gerado em `target\release\fps-booster.exe`. O Windows mostra um pedido de elevação UAC ao iniciar.

As dependências estão fixadas em `Cargo.lock` (versionado); a CI compila com `--locked` e Rust 1.95.0. Dependências principais (`Cargo.toml`):

```powershell
cargo add eframe@0.38.1 --no-default-features -F glow,default_fonts,accesskit
cargo add windows@0.101.0 -F Win32_Foundation,Win32_Security,Win32_System_Threading,Win32_System_Diagnostics_ToolHelp,Win32_System_ProcessStatus,Win32_System_Power,Win32_System_Registry,Win32_System_SystemInformation,Win32_System_Com,Win32_UI_Shell,Win32_UI_WindowsAndMessaging,Win32_Globalization
cargo add --build embed-resource@3.0.12
```

Os testes unitários são executados no Windows (chamam APIs Win32 e escrevem numa pasta temporária): limiares da pontuação, ganho e pontuação projetados, ordenação de dicas, leitura/serialização da sessão e das preferências, armazenamento atómico, validação de nomes de processos e classes de prioridade, recusa de anti-cheat, nomes dos planos de energia, completude e marcadores das 5 tabelas de idioma, apresentação localizada do relatório e da recuperação.

### Integração contínua

- `.github/workflows/ci.yml` é executado em envios para `main`, pull requests, execução manual e uma programação semanal (apenas auditoria):
  - Tarefa Windows: `cargo fmt --all --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked`, compilação de release e, em seguida, uma verificação da árvore de dependências (`cargo tree -e normal` para `x86_64-pc-windows-msvc`, falha se aparecer uma biblioteca HTTP/TLS/socket).
  - Tarefa de auditoria: `cargo audit` através de `rustsec/audit-check`, com `checks: write` e `issues: write`.
- `.github/workflows/windows-release.yml` executa formatação, lint e testes, compila com `--locked --release`, cria `SHA256SUMS.txt`, atesta a proveniência da compilação, carrega o artefacto e publica a Release a partir da secção correspondente de `CHANGELOG.md`; a execução manual só é permitida a partir de `main`.
- Os fluxos fixam as GitHub Actions por SHA de commit, usam `persist-credentials: false` no checkout, mantêm `contents: read` ao nível do fluxo e concedem `contents: write` apenas à tarefa de release. O Dependabot vigia Cargo e GitHub Actions semanalmente, agrupado.
- Executor: `windows-2022` (fixo) com Rust `1.95.0`.

### Elevação de administrador (UAC)

- [`assets/app.manifest`](assets/app.manifest) declara `requestedExecutionLevel level="requireAdministrator"`, compatibilidade Windows 10/11 e consciência de DPI.
- [`assets/app.rc`](assets/app.rc) referencia este manifesto como recurso `RT_MANIFEST` (ID 1).
- [`build.rs`](build.rs) compila e liga este recurso com `embed-resource`.

Numa máquina Windows, uma falha de incorporação do manifesto pára a compilação: não é produzido nenhum binário sem pedido UAC. Ao compilar de forma cruzada a partir do Linux sem `windres`/`llvm-rc`, a compilação apenas imprime um aviso (ver “Verificação cruzada”).

### Verificação cruzada (Linux)

```bash
rustup target add x86_64-pc-windows-gnu
cargo check --locked --target x86_64-pc-windows-gnu
cargo clippy --locked --target x86_64-pc-windows-gnu --all-targets -- -D warnings
cargo build --locked --release --target x86_64-pc-windows-gnu
```

Sem `x86_64-w64-mingw32-windres` ou `llvm-rc`, o manifesto não é incorporado durante a compilação cruzada e `build.rs` imprime um aviso. Com uma ferramenta de recursos (por exemplo llvm-mingw no `PATH`), o manifesto é compilado e uma compilação completa pode produzir o `.exe`. Os testes unitários precisam de uma máquina Windows (ou Wine); são executados na CI em `windows-2022`.

---

## Estrutura do projeto

```text
fps-booster/
├── .github/
│   ├── dependabot.yml        # Weekly Cargo and GitHub Actions updates
│   ├── ISSUE_TEMPLATE/       # Bug report, feature request, protected game forms
│   ├── pull_request_template.md
│   └── workflows/
│       ├── ci.yml            # fmt, clippy, tests, build, no-network check, cargo audit
│       └── windows-release.yml  # MSVC build, checksum, provenance, Release
├── assets/
│   ├── app.manifest          # UAC requireAdministrator, DPI, Windows 10/11
│   ├── app.ico               # Multi-size application icon (16, 32, 48, 256)
│   ├── app.rc                # RT_MANIFEST, ICON and VERSIONINFO resources
│   ├── icon_64.rgba          # Raw 64x64 RGBA for the window icon and header logo
│   └── icon_256.png          # Icon preview used in the README
├── src/
│   ├── main.rs               # eframe entry point, single instance, window icon
│   ├── settings.rs           # Remembered target, options and Auto-boost
│   ├── storage.rs            # Known folder, atomic writes, bounded reads, link refusal
│   ├── i18n/                 # Language enum, keys (+ ALL lists), preference file, 5 tables
│   │   └── mod.rs, keys.rs, en_ui.rs, en_msg.rs, fr_ui.rs, fr_msg.rs,
│   │       es_ui.rs, es_msg.rs, de_ui.rs, de_msg.rs, pt_ui.rs, pt_msg.rs
│   ├── ui/
│   │   ├── mod.rs            # eframe::App implementation and panels
│   │   ├── app.rs            # State, recovery, Auto-boost, orchestration
│   │   ├── cards.rs          # Header, recovery banner, target game, readiness score
│   │   ├── options.rs        # Presets, options and Auto-boost
│   │   ├── controls.rs       # Action button, active chips, report and log
│   │   ├── model.rs          # Neutral outcomes, report/recovery rendering, formatting
│   │   ├── style.rs          # Styles and visual components
│   │   └── worker.rs         # Worker thread (write-ahead session, priority, power, RAM)
│   └── optimizer/
│       ├── mod.rs            # Localized typed errors, RAII, Win32 conversions
│       ├── diagnostic.rs     # Readiness score (pure scoring functions + tests)
│       ├── process.rs        # Processes, priority classes, image check, anti-cheat
│       ├── power.rs          # Power plans, saved original GUID
│       ├── memory.rs         # Working set reduction and available memory before/after
│       └── session.rs        # Versioned session log, atomic storage, quarantine
├── build.rs                  # UAC manifest, icon and version resources integration
├── tools/
│   └── make_icon.py          # Generates the icon files (no third-party library)
├── Cargo.toml / Cargo.lock   # Dependencies locked (Rust 1.95)
├── CHANGELOG.md              # Version history
├── SECURITY.md               # Private vulnerability reporting, API audit card
├── PRIVACY.md                # No data collection, list of local files
├── CONTRIBUTING.md           # Build, checks, i18n rules
├── LICENSE                   # MIT
├── README.md                 # English
├── README.fr.md              # Français
├── README.es.md              # Español
├── README.de.md              # Deutsch
└── README.pt.md              # Português
```

## Histórico e licença

- [CHANGELOG.md](CHANGELOG.md) lista as alterações em v0.1.0, v1.3.1, v1.3.0, v1.2.0, v1.1.0 e v1.0.0.
- Problemas de segurança: ver [SECURITY.md](SECURITY.md). Não abra um problema público para uma vulnerabilidade.
- Contribuições: ver [CONTRIBUTING.md](CONTRIBUTING.md).
- Licença: [MIT](LICENSE).
