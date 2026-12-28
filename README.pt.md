<div align="center">

<p>
  <a href="README.md"><img src="docs/assets/lang-en-inactive.svg" alt="English" height="34" /></a>&nbsp;&nbsp;<a href="README.pt.md"><img src="docs/assets/lang-pt-active.svg" alt="Português" height="34" /></a>
</p>

<br />

<img src="docs/assets/logo.svg" alt="Logótipo RbxMulti Manager" width="84" height="84" />

# RbxMulti Manager

### Gestor Multi-Instância de Roblox para Windows — Gratuito, Open-Source e Sem Injeção

<p>
  <a href="https://github.com/TheKillerMRM/RbxMulti-Manager/releases/latest"><img src="https://img.shields.io/github/v/release/TheKillerMRM/RbxMulti-Manager?style=flat&labelColor=1e293b&color=10b981&label=Release&logo=github&logoColor=white&cacheSeconds=300" alt="Última Release" /></a>
  <a href="https://github.com/TheKillerMRM/RbxMulti-Manager/releases"><img src="https://img.shields.io/github/downloads/TheKillerMRM/RbxMulti-Manager/total?style=flat&labelColor=1e293b&color=38bdf8&label=Downloads&logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAxNiAxNiIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjEuOCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNOCAydjhtMCAwbC0zLTNtMyAzbDMtM00zIDEzaDEwIi8%2BPC9zdmc%2B&cacheSeconds=300" alt="Total de Downloads" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/Licen%C3%A7a-MIT-8b5cf6?style=flat&labelColor=1e293b&logo=opensourceinitiative&logoColor=white" alt="Licença MIT" /></a>
  <img src="https://img.shields.io/badge/C%C3%B3digo_Aberto-100%25-22c55e?style=flat&labelColor=1e293b&logo=git&logoColor=white" alt="100% Código Aberto" />
  <br />
  <img src="https://img.shields.io/badge/Plataforma-Windows_10%2F11-0ea5e9?style=flat&labelColor=1e293b&logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAxNiAxNiIgZmlsbD0iI2ZmZiI%2BPHBhdGggZD0iTTEgMWg2LjV2Ni41SDF6bTcuNSAwSDE1djYuNUg4LjV6TTEgOC41aDYuNVYxNUgxem03LjUgMEgxNVYxNUg4LjV6Ii8%2BPC9zdmc%2B" alt="Windows 10/11" />
  <img src="https://img.shields.io/badge/Feito_em-Rust-ea580c?style=flat&labelColor=1e293b&logo=rust&logoColor=white" alt="Feito em Rust" />
  <img src="https://img.shields.io/badge/Custo-100%25_Gratuito_%E2%80%A2_Sem_Chaves-14b8a6?style=flat&labelColor=1e293b&logo=roblox&logoColor=white" alt="100% Gratuito, Sem Chaves" />
  <img src="https://img.shields.io/badge/Seguran%C3%A7a-Zero_Inje%C3%A7%C3%A3o_DLL-6366f1?style=flat&labelColor=1e293b&logo=adguard&logoColor=white" alt="Zero Injeção DLL" />
</p>

<p>
  <a href="#-porquê-usar-o-rbxmulti-manager">Porquê Usar?</a> •
  <a href="#-download-e-início-rápido">Download</a> •
  <a href="#-interface-e-funcionalidades-aba-por-aba">Funcionalidades</a> •
  <a href="#-segurança-privacidade-e-proteção">Segurança</a> •
  <a href="#-arquitetura-e-tecnologias">Arquitetura</a> •
  <a href="#-compilar-a-partir-do-código-fonte">Compilar</a> •
  <a href="#-perguntas-frequentes-faq">FAQ</a> •
  <a href="#-licença">Licença</a>
</p>

</div>

---

## 💡 Porquê usar o RbxMulti Manager?

Quase todas as ferramentas de multi-instância e gestão de contas Roblox disponíveis no mercado acabam no mesmo problema: **ou são pagas, ou obrigam a passar por sistemas cansativos de chaves de ativação válidas por apenas 24 horas**, exigindo anúncios e renovações diárias só para usar funções básicas.

**O RbxMulti Manager foi criado para a comunidade para acabar com isso de vez.** Eis porque deve usá-lo:

- 🌍 **100% de Código Aberto (Open Source):** Todo o código-fonte está disponível publicamente neste repositório sob a [Licença MIT](LICENSE). Sem código ofuscado, sem caixas pretas e sem funções escondidas — pode auditar e compilar a sua própria versão quando quiser.
- 🔓 **100% Gratuito para Sempre — Sem Chaves de 24h:** Sem subscrições, sem renovações diárias de chave, sem links de anúncios e sem planos pagos escondidos.
- 🧩 **Tudo num Só Programa:** Substitui várias ferramentas separadas ao reunir gestão de contas, multi-instância, limitador/desbloqueador de FPS, editor offline de FastFlags/XML, Anti-AFK humanizado e HUD de desempenho num único executável leve.
- 🛡️ **Zero Injeção de DLL:** Nunca altera, injeta ou lê memória do cliente Roblox. Tudo funciona externamente através de APIs nativas do Windows e ficheiros oficiais de configuração do Roblox.
- ⚡ **Desempenho Nativo em Rust:** Desenvolvido em Rust com loop de eventos de baixíssimo consumo em repouso (`Macroquad` + `Miniquad` otimizado), deixando mais CPU e GPU livres para abrir ainda mais contas simultâneas.
- 🔐 **Privacidade Local com DPAPI:** Os cookies de sessão são cifrados localmente com **Windows DPAPI**, vinculados exclusivamente à sua conta de utilizador do Windows e nunca enviados para servidores de terceiros.

---

## ✨ Resumo de Funcionalidades

| Módulo | O que faz |
| :--- | :--- |
| **Contas & Login** | Login oficial isolado via WebView2, cookies cifrados com DPAPI, avatares circulares, grupos, lançamento escalonado em lote e perfis Eco/Config por conta. |
| **Motor Multi-Instância** | Bloqueio nativo de mutex (`ROBLOX_singletonEvent` / `ROBLOX_singletonMutex`), deteção de Roblox/Bloxstrap/Fishstrap, organização em grelha, destaque visual e prioridade de CPU. |
| **Limitador & Desbloqueador FPS** | Controlo global e por conta (`5`–`999` FPS), desbloqueio acima de 240 FPS, redução de CPU em segundo plano e estimativa de capacidade ajustada ao seu hardware. |
| **Config Roblox Offline** | Sincronização com `GlobalBasicSettings_13.xml`, FastFlags (`ClientAppSettings.json`), Dark Mode sincronizado, presets de resolução e perfis reutilizáveis. |
| **Anti-AFK Humanizado** | Modos Híbrido, Silencioso e Pulso de Foco, intervalos aleatórios (`1`–`18 min`), timers independentes por janela, proteção de jogo ativo e atalho global `F8`. |
| **Monitor & HUD Externo** | FPS real + 1% Low via ETW, telemetria de GPU/CPU/RAM (`NVML`, `AMD ADL`, `PDH`, `HWiNFO`, `LibreHardwareMonitor`) e editor drag-and-drop de overlays GDI. |
| **Definições & Auto-Updater** | 5 idiomas instantâneos (`PT`, `EN`, `ES`, `ZH`, `JA`), iniciar com o Windows, bandeja do sistema, modo Portátil/Instalado e atualizador via GitHub Releases. |

---

## 📦 Download e Início Rápido

Transfira a versão mais recente em [**GitHub Releases**](https://github.com/TheKillerMRM/RbxMulti-Manager/releases/latest):

| Edição | Ficheiro | Armazenamento de Dados | Ideal para |
| :--- | :--- | :--- | :--- |
| **Instalável** | `RbxMultiManager-Setup.exe` | `%APPDATA%\RbxMultiManager` | Instalação tradicional no Windows com atalhos e atualizações automáticas |
| **Portátil** | `RbxMultiManager-Portatil.zip` | `.\data\` (via `portable.flag`) | Pen USB, pastas organizadas ou uso sem instalação (inclui `RbxMultiSensors\`) |

### Primeiros Passos

1. **Instale ou extraia** o ficheiro da release e abra o `RbxMultiManager.exe`.
2. Na aba **Contas & Login**, clique em **`+ Adicionar Conta`** para iniciar sessão na janela isolada oficial do Roblox (WebView2) — ou cole o cookie `.ROBLOSECURITY` manualmente.
3. Confirme que **Multi-Instância** está ativo na barra superior (ativado automaticamente antes de lançamentos em lote).
4. Selecione as contas desejadas, escolha **Página Inicial** ou insira um **Place ID / Link / Servidor Privado / Job ID** e clique em **Abrir Selecionadas**.

> [!NOTE]
> **Requisitos do Sistema:** Windows 10 ou Windows 11 (64-bit) e Microsoft Edge WebView2 Runtime (já incluído no Windows 11 e Windows 10 atualizado). Permissões de Administrador são **opcionais** — apenas necessárias para FPS em tempo real via ETW e sensores de temperatura/tensão de hardware.

---

## 🖥️ Interface e Funcionalidades (Aba por Aba)

### 1. Contas & Login

Faça a gestão de todas as suas contas Roblox num só sítio, com cookies cifrados localmente via Windows DPAPI (`CryptProtectData` / `CryptUnprotectData`):

- **Login Oficial (WebView2):** Abre uma sessão temporária isolada em `https://www.roblox.com/login` e captura automaticamente o cookie `.ROBLOSECURITY`, ID, nome de utilizador e avatar circular — ou permite colar o cookie manualmente.
- **Lançamento Multi-Contas:** Selecione várias contas e abra-as diretamente na Página Inicial ou num jogo específico (Place ID, link, Servidor Privado ou `JobId`) com atraso escalonado.
- **Personalização por Conta:** Ative o modo **Eco AFK** num clique, aplique **Perfis** reutilizáveis, ajuste FPS individual, resolução (`360x240` a `1920x1080`), qualidade gráfica, API gráfica, redução de CPU/GPU, volume e Anti-AFK, além de reordenar a lista com as setas.
- **Pesquisa, Filtros e Backup Seguro:** Filtre por grupo (`Principal`, `Farm`, `Alt`, `Teste`), valide sessões e exporte um backup (`accounts_backup.json`) sem expor tokens secretos.

![Aba Contas e Login](docs/screenshots/01-accounts.png)

---

### 2. Multi-Instância

Execute várias instâncias do cliente Roblox no Windows ao mesmo tempo sem que uma feche a outra:

- **Motor de Instância Única (Mutex):** Cria os objetos `ROBLOX_singletonEvent` e `ROBLOX_singletonMutex` (e encerra handles de instância única já abertos, se necessário) para impedir o fecho automático de clientes anteriores.
- **Intervalo entre Contas:** Slider configurável (`1.0 s` – `15.0 s`) para espaçar a abertura das janelas e aplicar corretamente as configurações individuais.
- **Deteção e Controlo de Janelas:** Deteta instalações (`Roblox`, `Bloxstrap`, `Fishstrap`) e janelas ativas com PID e caminho do executável.
- **Organização em Grelha e Prioridade:** Organize todas as janelas abertas em grelha (**Organizar em Grade**), foque/destaque qualquer instância, alterne prioridade baixa de CPU ou feche janelas individuais/todas de uma vez.

![Aba Multi-Instância](docs/screenshots/02-multi-instance.jpg)

---

### 3. Limitador FPS

Controle a taxa de quadros globalmente ou por conta para maximizar fluidez ou poupar recursos durante farm/AFK:

- **Limite e Desbloqueio de FPS:** Escreve `DFIntTaskSchedulerTargetFps` (`5` – `999` FPS) e, opcionalmente, define `FFlagTaskSchedulerLimitTargetFpsTo2402 = false` para desbloquear acima de 240 FPS.
- **Presets Rápidos:** Atalhos de um clique (`10 Eco AFK`, `24 Leve`, `30 Multi`, `60 Padrão`, `120 Fluido`, `144 Hz`, `240 Hz`, `Ilimitado`) mais campo numérico personalizado.
- **Prioridade Reduzida em Segundo Plano:** Coloca janelas inativas em `BELOW_NORMAL` sem afetar o desempenho da janela em foco.
- **Estimativa Ajustada ao PC:** Deteta CPU, RAM e GPU para apresentar gráfico de FPS real (ETW), simular `1 conta` vs. `N contas` e calcular a capacidade recomendada a 60 FPS e 24 FPS Eco.

![Aba Limitador FPS](docs/screenshots/03-fps-limiter.jpg)

---

### 4. Config Roblox

Edite as definições do Roblox offline sem precisar de abrir um jogo e crie perfis reutilizáveis:

- **Configurações do Jogo (`GlobalBasicSettings_13.xml`):** Ajuste Qualidade Gráfica Automática/Manual (`1`–`10`), Volume e Sensibilidade do Rato (10 barras), Modo de Câmara, Ecrã Inteiro, Shift Lock, Estatísticas de Desempenho e Dark Mode (`appStorage.json` + sincronização com a conta). Alterações feitas dentro do jogo também são lidas automaticamente.
- **Otimizações Gráficas (FastFlags / `ClientAppSettings.json`):** Escolha a API Gráfica (`Automático`, `D3D11`, `Vulkan`, `OpenGL`), presets de resolução global (`360x240` – `1920x1080`), desativação de sombras (`FIntRenderShadowIntensity = 0`), texturas baixas, remoção de Pós-Processamento (`FFlagDisablePostFx`) e redução de telemetria — com pré-visualização JSON em tempo real.
- **Perfis Reutilizáveis:** Alterne entre **Config. Gerais**, **+ Criar / Editar** e **Meus Perfis** para criar presets completos e aplicá-los em lote às contas selecionadas.

![Aba Config Roblox](docs/screenshots/04-roblox-config.jpg)

---

### 5. Anti-AFK

Evite a desconexão automática por inatividade (20 minutos) em todas as janelas abertas:

- **Três Métodos de Pulso:**
  - **Híbrido (Recomendado):** Combina envio silencioso com pulsos leves de foco quando necessário.
  - **Janela Silenciosa:** Envia mensagens `PostMessageW` sem roubar o foco do utilizador.
  - **Pulso de Foco:** Foca brevemente a janela e envia teclas por hardware (`SendInput`).
- **Agendamento Humanizado e Aleatório:** Intervalo fixo ou aleatório Min–Máx (`1`–`18 min`), temporizadores independentes por janela, variação de pausas/teclas (`Espaço`, `W/S`, `Setas`) e deteção automática de janelas.
- **Proteção de Jogo Ativo:** Ignora a janela em foco se estiver a jogar ativamente (inatividade `< 10 s`) e regista todos os pulsos no histórico da aba.

![Aba Anti-AFK](docs/screenshots/05-anti-afk.jpg)

---

### 6. Desempenho

Monitorização de hardware em tempo real e HUD flutuante externo sem injeção de DLLs:

- **Telemetria em Tempo Real:** Mede FPS, 1% Low e frametime por instância via **ETW** do Windows (`DXGI`/`D3D9`, requer Administrador), além de uso/temperatura/clock/energia de GPU e CPU e RAM via Win32, NVML, AMD ADL, PDH, memória partilhada do HWiNFO e bridge `RbxMultiSensors.exe` (LibreHardwareMonitor).
- **HUD Flutuante Externo:** Desenha overlays transparentes ao clique (`WS_EX_TRANSPARENT | WS_EX_LAYERED`) sobre cada janela selecionada, ocultando automaticamente quando outra janela está por cima, com controlo `HUD ON/OFF` individual.
- **Editor Visual & 31+ Sensores:** No **Editor de Overlay**, pode arrastar, redimensionar, alinhar e personalizar valores, barras, gráficos, relógio e nome da conta em 5 presets integrados ou layouts próprios.

![Aba Desempenho](docs/screenshots/06-performance.jpg)

---

### 7. Configurações

Definições gerais do aplicativo, idioma e atualizações:

- **Idioma Instantâneo:** Alterne entre `Automático` (deteção do sistema), `Português`, `English`, `Español`, `中文 (简体)` e `日本語` sem reiniciar.
- **Integração com o Windows:** Ative **Iniciar com o Windows**, **Iniciar Minimizado na Bandeja**, minimize para a bandeja no momento e consulte o modo de armazenamento ativo (`Portátil data\` ou `Instalado %APPDATA%`).
- **Atualizador GitHub:** Verifique novas versões, ative atualizações automáticas ou selecione e instale uma release específica diretamente pelo GitHub.

![Aba Configurações](docs/screenshots/07-settings.jpg)

---

## 🛡️ Segurança, Privacidade e Proteção

A segurança das suas contas é um pilar central do RbxMulti Manager:

| Proteção | Implementação |
| :--- | :--- |
| **Sem Injeção de Memória** | Zero injeção de DLL, zero modificação do executável e zero hooks no processo do Roblox. |
| **Encriptação DPAPI Local** | Os cookies `.ROBLOSECURITY` são cifrados com `CryptProtectData` do Windows antes de gravar em disco (`state.json`) e só podem ser decifrados pelo mesmo utilizador no mesmo PC. |
| **Sessão de Login Isolada** | O WebView2 corre num perfil temporário em `%TEMP%`, eliminado automaticamente assim que a sessão é capturada ou a janela é fechada. |
| **Gravação Atómica** | As definições são gravadas em `state.json.tmp` antes de substituir `state.json`, evitando corrupção de ficheiros em encerramentos inesperados. |
| **Backups Sem Segredos** | A exportação (`accounts_backup.json`) remove automaticamente todos os cookies cifrados e em texto simples. |
| **Restauro Seguro de Config** | Overrides aplicados por conta durante o lançamento fazem snapshot prévio de XML/FastFlags e restauram os ficheiros originais após abrir a instância. |

---

## 🏗️ Arquitetura e Tecnologias

### Stack Técnica

- **Core:** Rust (`edition = "2021"`), compilado com `opt-level = 3`, `lto = "thin"`, `codegen-units = 1`, `strip = true`
- **Interface Gráfica:** `macroquad` + `vendor/miniquad` adaptado (event loop bloqueante com sono adaptativo para consumo quase nulo em repouso)
- **Integração Windows:** `windows-sys`, `windows`, `windows-core`, `webview2-com`
- **Rede & Dados:** `ureq` (cliente HTTP TLS), `serde` / `serde_json`, `png`
- **Sensores de Hardware:** Sidecar opcional `.NET 8` `RbxMultiSensors.exe` com `LibreHardwareMonitorLib` (comunicação JSON via `stdout`)

### Estrutura do Projeto

```text
RbxMulti-Manager/
├── build.rs                 # Gerador procedural SDF de ícone .ico e embedding de recurso Win32
├── Cargo.toml               # Dependências, features Win32 e perfil de compilação release
├── MECHANICS.md             # Especificação técnica de mecânicas e parâmetros
├── vendor/miniquad/         # Patch local do miniquad para baixo uso de CPU/GPU em repouso
├── docs/screenshots/        # Capturas de ecrã de todas as 7 abas
└── src/
    ├── main.rs              # Máquina de estado, 7 abas da UI, workers mpsc e loop principal
    ├── ui.rs                # Widgets immediate-mode, tema escuro, ícones SDF e fontes CJK
    ├── models.rs            # Estado serializável, perfis de conta, itens de overlay e presets
    ├── storage.rs           # Caminhos Portátil/Instalado, criptografia DPAPI e gravação atómica
    ├── win_engine.rs        # Lock de mutex, launcher, grelha de janelas, Anti-AFK e bandeja
    ├── perf_monitor.rs      # Captura ETW de FPS, telemetria NVML/ADL/PDH/HWiNFO/LHM e HUD GDI
    ├── roblox_api.rs        # Validação de sessão, ticket CSRF, avatares e sincronização de tema
    ├── roblox_config.rs     # GlobalBasicSettings_13.xml, appStorage.json e ClientAppSettings.json
    ├── web_login.rs         # Subprocesso WebView2 isolado para login oficial no Roblox
    ├── updater.rs           # Verificação de GitHub Releases, download e auto-substituição
    └── i18n.rs              # Motor de tradução instantânea (PT, EN, ES, ZH, JA)
```

---

## ⌨️ Atalhos de Teclado e Argumentos CLI

### Atalhos de Teclado

| Atalho | Ação |
| :--- | :--- |
| `1` – `7` | Alternar diretamente entre as 7 abas (fora de campos de texto ou modais) |
| `F5` | Atualizar instalações do Roblox, instâncias em execução e avatares |
| `F8` | **Atalho global** — disparar um pulso Anti-AFK imediato em qualquer janela |
| `Esc` | Fechar modal ativo ou remover foco do campo de texto |

<details>
<summary><strong>Argumentos Avançados de Linha de Comandos (clique para expandir)</strong></summary>

<br />

| Flag | Descrição |
| :--- | :--- |
| `--demo` | Inicia em modo de demonstração isolado com contas, instâncias e telemetria simuladas (não lê nem altera dados reais). |
| `--minimized` | Inicia a aplicação oculta diretamente na Bandeja do Sistema do Windows. |
| `--lang <código\|auto>` | Define o idioma da interface ao abrir (`auto`, `pt`, `en`, `es`, `zh`, `ja`). |
| `--tab <0-6>` | Abre diretamente numa aba específica (`0` = Contas … `6` = Configurações). |
| `--width <px>` / `--height <px>` | Define largura e altura iniciais da janela (`320`–`3840` × `400`–`2160`). |
| `--no-elevate` | Evita o pedido automático de elevação UAC ao iniciar. |

</details>

---

## 🛠️ Compilar a partir do Código-Fonte

### Pré-requisitos

- **Windows 10 / 11** (64-bit)
- **Toolchain Rust** via [rustup.rs](https://rustup.rs/) (`stable-x86_64-pc-windows-msvc`)
- **Visual Studio Build Tools** com Windows 10/11 SDK (`rc.exe` é usado automaticamente pelo `build.rs` para embutir o ícone do executável)

### Comandos de Compilação

```powershell
# 1. Clonar o repositório
git clone https://github.com/TheKillerMRM/RbxMulti-Manager.git
cd RbxMulti-Manager

# 2. Compilar o binário otimizado de release
cargo build --release
```

O executável compilado será gerado em:

```text
target\release\rbx_multi_manager.exe
```

> [!TIP]
> **Modo Portátil:** Para executar o seu binário compilado em modo portátil (guardando todas as configurações e contas cifradas numa pasta local `data\` em vez de `%APPDATA%`), basta criar um ficheiro vazio chamado `portable.flag` na mesma pasta do `.exe`.

---

## ❓ Perguntas Frequentes (FAQ)

<details>
<summary><strong>O RbxMulti Manager é seguro? Posso levar ban na conta do Roblox?</strong></summary>

O RbxMulti Manager é **100% externo e nunca injeta DLLs nem altera a memória do Roblox**. A multi-instância utiliza o mecanismo nativo de mutex do Windows (`ROBLOX_singletonEvent`), as configurações usam os ficheiros oficiais `GlobalBasicSettings_13.xml` e `ClientAppSettings.json`, os overlays são janelas GDI independentes e o login segue o fluxo oficial de authentication tickets.

</details>

<details>
<summary><strong>Porque é que o programa pede permissões de Administrador ao abrir?</strong></summary>

A elevação de Administrador é exigida pelo Windows apenas para duas funções opcionais de telemetria:
1. **FPS real e 1% Low via ETW** (`DXGI`/`D3D9` Event Tracing for Windows).
2. **Sensores de temperatura/tensão de hardware** através da bridge `LibreHardwareMonitor`.

Se recusar a elevação ou abrir com `--no-elevate`, a gestão de contas, multi-instância, limitador de FPS, config offline e Anti-AFK continuam a funcionar normalmente.

</details>

<details>
<summary><strong>Porque é que o Windows SmartScreen / Defender mostrou um aviso?</strong></summary>

Executáveis open-source independentes sem certificado comercial de assinatura digital costumam acionar o aviso genérico de "Fornecedor Desconhecido" do Windows SmartScreen. Como o projeto é totalmente open-source, pode auditar o código neste repositório e compilar o seu próprio executável com `cargo build --release`.

</details>

<details>
<summary><strong>Funciona com Bloxstrap ou Fishstrap?</strong></summary>

Sim. O RbxMulti Manager procura automaticamente em `%LOCALAPPDATA%\Roblox\Versions`, `%LOCALAPPDATA%\Bloxstrap\Versions`, `%LOCALAPPDATA%\Fishstrap\Versions` e `Program Files` para detetar o `RobloxPlayerBeta.exe` mais recente.

</details>

<details>
<summary><strong>Como migro os meus dados entre o modo Portátil e o Instalado?</strong></summary>

Copie `state.json` (e opcionalmente a pasta `avatars\`) entre `.\data\` e `%APPDATA%\RbxMultiManager`. Os cookies cifrados com DPAPI continuam válidos na **mesma conta de utilizador do Windows** no mesmo PC; ao mudar de computador, basta autenticar novamente as contas.

</details>

---

## 🤝 Contribuir e Suporte

Contribuições, reportes de bugs, traduções e sugestões são sempre bem-vindos!

1. **Encontrou um erro ou tem uma ideia?** Abra uma issue em [GitHub Issues](https://github.com/TheKillerMRM/RbxMulti-Manager/issues).
2. **Quer contribuir com código?** Faça um fork, crie uma branch (`git checkout -b feat/minha-melhoria`), faça commit das alterações e abra um Pull Request.

---

## 📄 Licença

O **RbxMulti Manager** é software **100% de código aberto** distribuído sob a [**Licença MIT**](LICENSE). Pode usar, estudar, modificar, compilar e distribuir livremente mantendo o aviso de licença original.

---

## ⚠️ Aviso Legal

> Este projeto é uma ferramenta comunitária independente e open-source, **sem qualquer afiliação, patrocínio ou endosso da Roblox Corporation**. "Roblox" e marcas associadas pertencem à Roblox Corporation.

---

<div align="center">

Se o **RbxMulti Manager** o livrou de paywalls ou chaves de 24 horas, deixe uma ⭐ **Star** no repositório!

<p>
  <a href="#rbxmulti-manager">⬆️ Voltar ao Topo</a> •
  <a href="https://github.com/TheKillerMRM/RbxMulti-Manager/releases/latest">📦 Última Release</a> •
  <a href="README.md">🇺🇸 Read in English</a>
</p>

</div>
