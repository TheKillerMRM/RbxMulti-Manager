<p align="center">
  <strong>Idioma:</strong> <a href="README.md">🇺🇸 English</a> | 🇵🇹 <strong>Português</strong>
</p>

# RbxMulti Manager

O **RbxMulti Manager** é uma aplicação nativa para Windows desenvolvida em **Rust** para gerir várias contas Roblox, executar múltiplas instâncias em simultâneo, limitar/desbloquear FPS, editar configurações offline e FastFlags, automatizar pulsos Anti-AFK e monitorizar o desempenho em tempo real com overlays externos sem injeção.

---

## Download

Transfira a versão mais recente em [GitHub Releases](https://github.com/TheKillerMRM/RbxMulti-Manager/releases/latest):

- **Instalável:** `RbxMultiManager-Setup.exe` (guarda os dados em `%APPDATA%\RbxMultiManager`)
- **Portátil:** `RbxMultiManager-Portatil.zip` (basta extrair e executar `RbxMultiManager.exe`; inclui `portable.flag` para guardar dados em `data\` e `RbxMultiSensors\` para telemetria de hardware)

---

## Interface e Funcionalidades (Aba por Aba)

- [1. Contas & Login](#1-contas--login)
- [2. Multi-Instância](#2-multi-instância)
- [3. Limitador FPS](#3-limitador-fps)
- [4. Config Roblox](#4-config-roblox)
- [5. Anti-AFK](#5-anti-afk)
- [6. Desempenho](#6-desempenho)
- [7. Configurações](#7-configurações)

---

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

## Atalhos de Teclado

| Atalho | Ação |
| :--- | :--- |
| `1` – `7` | Alternar entre as 7 abas (fora de campos de texto ou modais) |
| `F5` | Atualizar instalações, instâncias ativas e avatares |
| `F8` | Atalho global — disparar pulso Anti-AFK imediato |
| `Esc` | Fechar modal ativo ou tirar foco do campo de texto |

---

## Compilar a partir do Código-Fonte

Requer **Windows** e a toolchain **Rust** (`edition = "2021"`):

```powershell
cargo build --release
```

O executável será gerado em `target\release\rbx_multi_manager.exe`.
