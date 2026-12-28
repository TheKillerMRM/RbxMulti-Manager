use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum AppLanguage {
    #[default]
    Auto,
    Pt,
    En,
    Es,
    Zh,
    Ja,
}

impl AppLanguage {
    pub fn all() -> [AppLanguage; 6] {
        [
            AppLanguage::Auto,
            AppLanguage::Pt,
            AppLanguage::En,
            AppLanguage::Es,
            AppLanguage::Zh,
            AppLanguage::Ja,
        ]
    }

    pub fn native_name(&self) -> &'static str {
        match self {
            AppLanguage::Auto => "Automático",
            AppLanguage::Pt => "Português",
            AppLanguage::En => "English",
            AppLanguage::Es => "Español",
            AppLanguage::Zh => "中文 (简体)",
            AppLanguage::Ja => "日本語",
        }
    }

    pub fn resolved(self) -> AppLanguage {
        match self {
            AppLanguage::Auto => detect_system_language(),
            other => other,
        }
    }
}

/// Maps any BCP-47 / POSIX locale tag (e.g. "pt-BR", "pt-PT", "es-MX", "zh-CN", "ja-JP", "fr-FR")
/// to our supported AppLanguage. Both pt-BR and pt-PT map to Pt; unsupported locales fall back to En.
pub fn language_from_locale_tag(tag: &str) -> AppLanguage {
    let lower = tag.trim().to_ascii_lowercase().replace('_', "-");
    let primary = lower.split(['-', '.']).next().unwrap_or("");
    match primary {
        "pt" => AppLanguage::Pt,
        "es" => AppLanguage::Es,
        "zh" => AppLanguage::Zh,
        "ja" => AppLanguage::Ja,
        "en" => AppLanguage::En,
        _ => AppLanguage::En,
    }
}

#[cfg(windows)]
fn read_os_locale_tag() -> String {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetUserDefaultLocaleName(lp_locale_name: *mut u16, cch_locale_name: i32) -> i32;
    }
    let mut buf = [0u16; 85];
    let len = unsafe { GetUserDefaultLocaleName(buf.as_mut_ptr(), buf.len() as i32) };
    if len > 1 {
        String::from_utf16_lossy(&buf[..(len as usize - 1)])
    } else {
        "en-US".to_string()
    }
}

#[cfg(not(windows))]
fn read_os_locale_tag() -> String {
    std::env::var("LC_ALL")
        .or_else(|_| std::env::var("LANG"))
        .unwrap_or_else(|_| "en-US".to_string())
}

pub fn detect_system_language() -> AppLanguage {
    static DETECTED: OnceLock<AppLanguage> = OnceLock::new();
    *DETECTED.get_or_init(|| {
        let tag = read_os_locale_tag();
        language_from_locale_tag(&tag)
    })
}

struct TranslationRow {
    pt: &'static str,
    en: &'static str,
    es: &'static str,
    zh: &'static str,
    ja: &'static str,
}

const ROWS: &[TranslationRow] = &[
    // Sidebar & Brand
    TranslationRow { pt: "Gerenciador Multi-Instância", en: "Multi-Instance Manager", es: "Gestor Multi-Instancia", zh: "多开管理器", ja: "マルチインスタンス管理" },
    TranslationRow { pt: "Contas & Login", en: "Accounts & Login", es: "Cuentas y Login", zh: "账号与登录", ja: "アカウント" },
    TranslationRow { pt: "Multi-Instância", en: "Multi-Instance", es: "Multi-Instancia", zh: "多开管理", ja: "マルチ起動" },
    TranslationRow { pt: "Limitador FPS", en: "FPS Limiter", es: "Limitador FPS", zh: "帧率限制器", ja: "FPS リミッター" },
    TranslationRow { pt: "Config Roblox", en: "Roblox Config", es: "Config Roblox", zh: "Roblox 设置", ja: "Roblox 設定" },
    TranslationRow { pt: "Anti-AFK", en: "Anti-AFK", es: "Anti-AFK", zh: "防挂机", ja: "AFK 防止" },
    TranslationRow { pt: "Desempenho", en: "Performance", es: "Rendimiento", zh: "性能监控", ja: "パフォーマンス" },
    TranslationRow { pt: "Configurações", en: "Settings", es: "Ajustes", zh: "应用设置", ja: "アプリ設定" },
    TranslationRow { pt: "RESUMO DO SISTEMA", en: "SYSTEM SUMMARY", es: "RESUMEN DEL SISTEMA", zh: "系统概览", ja: "システム概要" },
    TranslationRow { pt: "Cliente Roblox:", en: "Roblox Client:", es: "Cliente Roblox:", zh: "Roblox 客户端:", ja: "Roblox クライアント:" },
    TranslationRow { pt: "Não encontrado", en: "Not found", es: "No encontrado", zh: "未找到", ja: "見つかりません" },
    TranslationRow { pt: "Atalhos: 1-7 Abas | F5 | F8", en: "Shortcuts: 1-7 Tabs | F5 | F8", es: "Atajos: 1-7 Pestañas | F5 | F8", zh: "快捷键: 1-7 标签 | F5 | F8", ja: "ショートカット: 1-7 タブ | F5 | F8" },
    TranslationRow { pt: "Atalhos: 1-6 Abas | F5 | F8", en: "Shortcuts: 1-6 Tabs | F5 | F8", es: "Atajos: 1-6 Pestañas | F5 | F8", zh: "快捷键: 1-6 标签 | F5 | F8", ja: "ショートカット: 1-6 タブ | F5 | F8" },

    // Top bar
    TranslationRow { pt: "Multi-Instância: ATIVO", en: "Multi-Instance: ON", es: "Multi-Instancia: ACTIVO", zh: "多开: 已开启", ja: "マルチ起動: ON" },
    TranslationRow { pt: "Multi-Instância: OFF", en: "Multi-Instance: OFF", es: "Multi-Instancia: OFF", zh: "多开: 已关闭", ja: "マルチ起動: OFF" },
    TranslationRow { pt: "Anti-AFK: OFF", en: "Anti-AFK: OFF", es: "Anti-AFK: OFF", zh: "防挂机: 关闭", ja: "AFK防止: OFF" },
    TranslationRow { pt: "Anti-AFK: Aguardando", en: "Anti-AFK: Waiting", es: "Anti-AFK: Esperando", zh: "防挂机: 等待中", ja: "AFK防止: 待機中" },
    TranslationRow { pt: "Atualizar (F5)", en: "Refresh (F5)", es: "Actualizar (F5)", zh: "刷新 (F5)", ja: "更新 (F5)" },
    TranslationRow { pt: "Bandeja", en: "Tray", es: "Bandeja", zh: "最小化到托盘", ja: "トレイへ" },

    // Accounts tab
    TranslationRow { pt: "Contas Roblox Conectadas", en: "Connected Roblox Accounts", es: "Cuentas Roblox Conectadas", zh: "已连接的 Roblox 账号", ja: "接続済み Roblox アカウント" },
    TranslationRow { pt: "Clique em '+ Adicionar Conta' para fazer login real no site do Roblox e capturar ID e sessão automaticamente.", en: "Click '+ Add Account' to sign in on Roblox and capture your ID and session automatically.", es: "Haz clic en '+ Añadir Cuenta' para iniciar sesión en Roblox y capturar ID y sesión automáticamente.", zh: "点击“+ 添加账号”在 Roblox 官网登录并自动获取 ID 和会话。", ja: "「+ アカウント追加」から Roblox にログインして ID とセッションを自動取得します。" },
    TranslationRow { pt: "+ Adicionar Conta", en: "+ Add Account", es: "+ Añadir Cuenta", zh: "+ 添加账号", ja: "+ アカウント追加" },
    TranslationRow { pt: "Lançamento Multi-Contas", en: "Multi-Account Launch", es: "Lanzamiento Multi-Cuenta", zh: "多账号启动", ja: "マルチアカウント起動" },
    TranslationRow { pt: "Página Inicial", en: "Home Page", es: "Página Principal", zh: "主页", ja: "ホーム画面" },
    TranslationRow { pt: "Entrar em Jogo (ID)", en: "Join Game (ID)", es: "Entrar a Juego (ID)", zh: "加入游戏 (ID)", ja: "ゲームに参加 (ID)" },
    TranslationRow { pt: "Abre o Roblox logado direto na Página Inicial para você escolher o jogo manualmente.", en: "Opens Roblox signed in directly on the Home Page so you can pick your game manually.", es: "Abre Roblox conectado directo en la Página Principal para elegir el juego manualmente.", zh: "登录并直接打开 Roblox 主页，方便手动选择游戏。", ja: "ログイン状態で Roblox ホーム画面を直接開き、手動でゲームを選べます。" },
    TranslationRow { pt: "Buscar conta, ID ou nota...", en: "Search account, ID or note...", es: "Buscar cuenta, ID o nota...", zh: "搜索账号、ID 或备注...", ja: "アカウント・ID・メモを検索..." },
    TranslationRow { pt: "Filtro: Todas", en: "Filter: All", es: "Filtro: Todas", zh: "筛选: 全部", ja: "フィルター: すべて" },
    TranslationRow { pt: "Avatares", en: "Avatars", es: "Avatares", zh: "刷新头像", ja: "アバター更新" },
    TranslationRow { pt: "Sel. Todas", en: "Select All", es: "Sel. Todas", zh: "全选", ja: "すべて選択" },
    TranslationRow { pt: "Limpar", en: "Clear", es: "Limpiar", zh: "清空", ja: "クリア" },
    TranslationRow { pt: "Exportar", en: "Export", es: "Exportar", zh: "导出", ja: "エクスポート" },
    TranslationRow { pt: "Abrir", en: "Launch", es: "Abrir", zh: "启动", ja: "起動" },
    TranslationRow { pt: "Eco", en: "Eco", es: "Eco", zh: "省电", ja: "エコ" },
    TranslationRow { pt: "Eco ON", en: "Eco ON", es: "Eco ON", zh: "省电开", ja: "エコON" },
    TranslationRow { pt: "Perfil", en: "Profile", es: "Perfil", zh: "配置", ja: "プロフ" },
    TranslationRow { pt: "Config", en: "Config", es: "Config", zh: "设置", ja: "設定" },
    TranslationRow { pt: "Validar", en: "Verify", es: "Validar", zh: "验证", ja: "確認" },
    TranslationRow { pt: "Relogar", en: "Re-login", es: "Reloguear", zh: "重登", ja: "再ログイン" },
    TranslationRow { pt: "Remover", en: "Remove", es: "Eliminar", zh: "删除", ja: "削除" },
    TranslationRow { pt: "Válida", en: "Valid", es: "Válida", zh: "有效", ja: "有効" },
    TranslationRow { pt: "Em Jogo", en: "In Game", es: "En Juego", zh: "游戏中", ja: "プレイ中" },
    TranslationRow { pt: "Expirada", en: "Expired", es: "Expirada", zh: "已过期", ja: "期限切れ" },
    TranslationRow { pt: "Sem Cookie", en: "No Cookie", es: "Sin Cookie", zh: "无会话", ja: "未接続" },
    TranslationRow { pt: "Validando...", en: "Checking...", es: "Validando...", zh: "验证中...", ja: "確認中..." },
    TranslationRow { pt: "Exemplo", en: "Sample", es: "Ejemplo", zh: "示例", ja: "サンプル" },
    TranslationRow { pt: "ECO AFK", en: "ECO AFK", es: "ECO AFK", zh: "省电挂机", ja: "エコAFK" },
    TranslationRow { pt: "Fechar", en: "Close", es: "Cerrar", zh: "关闭", ja: "閉じる" },
    TranslationRow { pt: "Salvar", en: "Save", es: "Guardar", zh: "保存", ja: "保存" },
    TranslationRow { pt: "Cancelar", en: "Cancel", es: "Cancelar", zh: "取消", ja: "キャンセル" },
    TranslationRow { pt: "Aplicar", en: "Apply", es: "Aplicar", zh: "应用", ja: "適用" },
    TranslationRow { pt: "Ativo", en: "Active", es: "Activo", zh: "已启用", ja: "有効" },
    TranslationRow { pt: "Editar", en: "Edit", es: "Editar", zh: "编辑", ja: "編集" },
    TranslationRow { pt: "Duplicar", en: "Duplicate", es: "Duplicar", zh: "复制", ja: "複製" },
    TranslationRow { pt: "Apagar", en: "Delete", es: "Borrar", zh: "删除", ja: "削除" },
    TranslationRow { pt: "Aplicar Sel.", en: "Apply Sel.", es: "Aplicar Sel.", zh: "应用选中", ja: "選択に適用" },

    // Multi-Instance tab
    TranslationRow { pt: "Controle Multi-Instância (Mutex Roblox)", en: "Multi-Instance Control (Roblox Mutex)", es: "Control Multi-Instancia (Mutex Roblox)", zh: "多开控制 (Roblox 互斥锁)", ja: "マルチインスタンス制御 (Roblox Mutex)" },
    TranslationRow { pt: "Permite abrir várias contas do Roblox ao mesmo tempo sem que o cliente feche as janelas anteriores.", en: "Allows opening multiple Roblox accounts simultaneously without the client closing previous windows.", es: "Permite abrir varias cuentas de Roblox a la vez sin que el cliente cierre ventanas anteriores.", zh: "允许同时打开多个 Roblox 账号，防止客户端关闭之前的窗口。", ja: "複数の Roblox アカウントを同時起動し、前のウィンドウが閉じられるのを防ぎます。" },
    TranslationRow { pt: "Ativar Multi-Instância", en: "Enable Multi-Instance", es: "Activar Multi-Instancia", zh: "开启多开", ja: "マルチ起動を有効化" },
    TranslationRow { pt: "Desativar Multi-Instância", en: "Disable Multi-Instance", es: "Desactivar Multi-Instancia", zh: "关闭多开", ja: "マルチ起動を無効化" },
    TranslationRow { pt: "Instâncias do Roblox em Execução", en: "Running Roblox Instances", es: "Instancias de Roblox en Ejecución", zh: "运行中的 Roblox 实例", ja: "実行中の Roblox インスタンス" },
    TranslationRow { pt: "Organizar Grade", en: "Tile Grid", es: "Organizar Cuadrícula", zh: "网格排列", ja: "グリッド整列" },
    TranslationRow { pt: "Minimizar Todas", en: "Minimize All", es: "Minimizar Todas", zh: "全部最小化", ja: "すべて最小化" },
    TranslationRow { pt: "Restaurar Todas", en: "Restore All", es: "Restaurar Todas", zh: "全部恢复", ja: "すべて復元" },
    TranslationRow { pt: "Fechar Todas", en: "Close All", es: "Cerrar Todas", zh: "全部关闭", ja: "すべて閉じる" },
    TranslationRow { pt: "Focar", en: "Focus", es: "Enfocar", zh: "置顶", ja: "フォーカス" },
    TranslationRow { pt: "Encerrar", en: "Kill", es: "Cerrar", zh: "结束", ja: "終了" },
    TranslationRow { pt: "Log de Eventos do Sistema", en: "System Event Log", es: "Registro de Eventos del Sistema", zh: "系统事件日志", ja: "システムイベントログ" },

    // FPS Limiter tab
    TranslationRow { pt: "Limitador de FPS (ClientAppSettings)", en: "FPS Limiter (ClientAppSettings)", es: "Limitador de FPS (ClientAppSettings)", zh: "帧率限制器 (ClientAppSettings)", ja: "FPS リミッター (ClientAppSettings)" },
    TranslationRow { pt: "Ativar Limitador de FPS", en: "Enable FPS Limiter", es: "Activar Limitador de FPS", zh: "启用帧率限制", ja: "FPS リミッターを有効化" },
    TranslationRow { pt: "Desbloquear acima de 240 FPS", en: "Unlock above 240 FPS", es: "Desbloquear más de 240 FPS", zh: "解锁 240 FPS 以上", ja: "240 FPS 以上を解放" },
    TranslationRow { pt: "Reduzir CPU em segundo plano", en: "Reduce background CPU", es: "Reducir CPU en segundo plano", zh: "降低后台 CPU 占用", ja: "バックグラウンド CPU を削減" },
    TranslationRow { pt: "Presets Rápidos de FPS", en: "Quick FPS Presets", es: "Presets Rápidos de FPS", zh: "快速帧率预设", ja: "クイック FPS プリセット" },
    TranslationRow { pt: "Aplicar FPS no Roblox", en: "Apply FPS to Roblox", es: "Aplicar FPS en Roblox", zh: "应用帧率到 Roblox", ja: "Roblox に FPS を適用" },
    TranslationRow { pt: "Capacidade Recomendada para o Seu PC", en: "Recommended Capacity for Your PC", es: "Capacidad Recomendada para tu PC", zh: "适合你电脑的推荐容量", ja: "お使いの PC の推奨キャパシティ" },
    TranslationRow { pt: "CPU estimada", en: "Estimated CPU", es: "CPU estimada", zh: "预计 CPU", ja: "推定 CPU" },
    TranslationRow { pt: "GPU estimada", en: "Estimated GPU", es: "GPU estimada", zh: "预计 GPU", ja: "推定 GPU" },
    TranslationRow { pt: "RAM estimada", en: "Estimated RAM", es: "RAM estimada", zh: "预计内存", ja: "推定 RAM" },
    TranslationRow { pt: "1 conta", en: "1 acct", es: "1 cta", zh: "1 账号", ja: "1 アカウント" },

    // Roblox Config & Profiles tabs
    TranslationRow { pt: "Configurações do Roblox", en: "Roblox Settings", es: "Configuración de Roblox", zh: "Roblox 设置", ja: "Roblox 設定" },
    TranslationRow { pt: "Config. Gerais", en: "General", es: "General", zh: "常规设置", ja: "一般設定" },
    TranslationRow { pt: "+ Criar / Editar", en: "+ Create / Edit", es: "+ Crear / Editar", zh: "+ 创建 / 编辑", ja: "+ 作成 / 編集" },
    TranslationRow { pt: "Ajustes globais do jogo, FastFlags, volume, sensibilidade e Dark Mode.", en: "Global game settings, FastFlags, volume, sensitivity, and Dark Mode.", es: "Ajustes globales del juego, FastFlags, volumen, sensibilidad y Modo Oscuro.", zh: "全局游戏设置、FastFlags、音量、灵敏度和深色模式。", ja: "ゲームのグローバル設定、FastFlags、音量、感度、ダークモード。" },
    TranslationRow { pt: "Veja, edite, duplique ou aplique os seus perfis salvos nas contas.", en: "View, edit, duplicate, or apply your saved profiles to accounts.", es: "Ver, editar, duplicar o aplicar tus perfiles guardados a las cuentas.", zh: "查看、编辑、复制或将保存的配置应用到账号。", ja: "保存済みプロファイルの閲覧・編集・複製・適用ができます。" },
    TranslationRow { pt: "Monte ou personalize todas as opções de um perfil reutilizável.", en: "Build or customize every option of a reusable account profile.", es: "Crea o personaliza todas las opciones de un perfil reutilizable.", zh: "构建或自定义可复用账号配置的所有选项。", ja: "再利用可能なアカウントプロファイルの全項目をカスタマイズします。" },
    TranslationRow { pt: "Presets:", en: "Presets:", es: "Presets:", zh: "预设:", ja: "プリセット:" },
    TranslationRow { pt: "Ultra Farm", en: "Ultra Farm", es: "Ultra Farm", zh: "极限挂机", ja: "ウルトラファーム" },
    TranslationRow { pt: "Equilibrado", en: "Balanced", es: "Equilibrado", zh: "均衡模式", ja: "バランス" },
    TranslationRow { pt: "Qualidade Máx.", en: "Max Quality", es: "Calidad Máx.", zh: "最高画质", ja: "最高品質" },
    TranslationRow { pt: "Limpar Flags", en: "Clear Flags", es: "Limpiar Flags", zh: "清除 Flags", ja: "Flags クリア" },
    TranslationRow { pt: "Ler do Roblox", en: "Read Roblox", es: "Leer Roblox", zh: "读取 Roblox", ja: "Roblox 読込" },
    TranslationRow { pt: "Salvar no Roblox", en: "Save to Roblox", es: "Guardar en Roblox", zh: "保存到 Roblox", ja: "Roblox に保存" },
    TranslationRow { pt: "Configurações do Jogo (Offline)", en: "Game Settings (Offline)", es: "Ajustes del Juego (Offline)", zh: "游戏设置 (离线)", ja: "ゲーム設定 (オフライン)" },
    TranslationRow { pt: "Edita GlobalBasicSettings_13.xml sem precisar abrir nenhum jogo.", en: "Edits GlobalBasicSettings_13.xml without needing to open any game.", es: "Edita GlobalBasicSettings_13.xml sin necesidad de abrir ningún juego.", zh: "无需打开游戏即可编辑 GlobalBasicSettings_13.xml。", ja: "ゲームを開かずに GlobalBasicSettings_13.xml を編集します。" },
    TranslationRow { pt: "Qualidade Gráfica Automática", en: "Automatic Graphics Quality", es: "Calidad Gráfica Automática", zh: "自动画质", ja: "自動グラフィック品質" },
    TranslationRow { pt: "Nível Gráfico Manual (1 a 10)", en: "Manual Graphics Level (1 to 10)", es: "Nivel Gráfico Manual (1 a 10)", zh: "手动画质等级 (1 至 10)", ja: "手動グラフィックレベル (1〜10)" },
    TranslationRow { pt: "Volume Principal", en: "Master Volume", es: "Volumen Principal", zh: "主音量", ja: "マスター音量" },
    TranslationRow { pt: "Volume do Jogo", en: "Game Volume", es: "Volumen del Juego", zh: "游戏音量", ja: "ゲーム音量" },
    TranslationRow { pt: "Sensibilidade do Mouse", en: "Mouse Sensitivity", es: "Sensibilidad del Ratón", zh: "鼠标灵敏度", ja: "マウス感度" },
    TranslationRow { pt: "Abrir em Tela Cheia", en: "Open in Fullscreen", es: "Abrir en Pantalla Completa", zh: "全屏启动", ja: "フルスクリーンで起動" },
    TranslationRow { pt: "Ativar Shift Lock (Trava de Mouse)", en: "Enable Shift Lock (Mouse Lock)", es: "Activar Shift Lock (Bloqueo de Ratón)", zh: "启用 Shift 锁定", ja: "Shift ロックを有効化" },
    TranslationRow { pt: "Mostrar Estatísticas de Desempenho", en: "Show Performance Stats", es: "Mostrar Estadísticas de Rendimiento", zh: "显示性能统计", ja: "パフォーマンス統計を表示" },
    TranslationRow { pt: "Estatísticas de Desempenho (Roblox)", en: "Performance Stats (Roblox)", es: "Estadísticas de Rendimiento (Roblox)", zh: "Roblox 性能统计", ja: "パフォーマンス統計 (Roblox)" },
    TranslationRow { pt: "Dark Mode no Menu Iniciar (Tema Escuro)", en: "Start Menu Dark Mode (Dark Theme)", es: "Modo Oscuro en el Menú de Inicio", zh: "启动菜单深色模式", ja: "スタートメニューのダークモード" },
    TranslationRow { pt: "Otimizações Gráficas (FastFlags)", en: "Graphics Optimizations (FastFlags)", es: "Optimizaciones Gráficas (FastFlags)", zh: "图形优化 (FastFlags)", ja: "グラフィック最適化 (FastFlags)" },
    TranslationRow { pt: "Aplicar Agora", en: "Apply Now", es: "Aplicar Ahora", zh: "立即应用", ja: "今すぐ適用" },
    TranslationRow { pt: "Desativar Sombras (Mais FPS)", en: "Disable Shadows (More FPS)", es: "Desactivar Sombras (Más FPS)", zh: "禁用阴影 (更高帧率)", ja: "影を無効化 (FPS向上)" },
    TranslationRow { pt: "Texturas Baixas (Modo Leve / Farm)", en: "Low Textures (Lite / Farm Mode)", es: "Texturas Bajas (Modo Ligero / Farm)", zh: "低质量纹理 (轻量/挂机模式)", ja: "低テクスチャ (軽量 / ファーム)" },
    TranslationRow { pt: "Texturas no Mínimo (Modo Batata)", en: "Minimum Textures (Potato Mode)", es: "Texturas al Mínimo (Modo Patata)", zh: "最低纹理 (极致省显存)", ja: "最小テクスチャ (超軽量)" },
    TranslationRow { pt: "Desativar Efeitos Pós-Processamento", en: "Disable Post-Processing Effects", es: "Desactivar Efectos Posprocesado", zh: "禁用后期处理效果", ja: "ポストプロセス効果を無効化" },
    TranslationRow { pt: "Reduzir Telemetria em Segundo Plano", en: "Reduce Background Telemetry", es: "Reducir Telemetría en Segundo Plano", zh: "减少后台遥测", ja: "バックグラウンド計測を削減" },
    TranslationRow { pt: "Prévia ClientAppSettings.json:", en: "ClientAppSettings.json Preview:", es: "Vista previa ClientAppSettings.json:", zh: "ClientAppSettings.json 预览:", ja: "ClientAppSettings.json プレビュー:" },
    TranslationRow { pt: "+ Novo Perfil", en: "+ New Profile", es: "+ Nuevo Perfil", zh: "+ 新建配置", ja: "+ 新規プロファイル" },
    TranslationRow { pt: "+ Salvar Perfil", en: "+ Save Profile", es: "+ Guardar Perfil", zh: "+ 保存配置", ja: "+ プロファイル保存" },
    TranslationRow { pt: "Atualizar Perfil", en: "Update Profile", es: "Actualizar Perfil", zh: "更新配置", ja: "プロファイル更新" },
    TranslationRow { pt: "Nome do Perfil:", en: "Profile Name:", es: "Nombre del Perfil:", zh: "配置名称:", ja: "プロファイル名:" },
    TranslationRow { pt: "Modelos rápidos:", en: "Quick templates:", es: "Plantillas rápidas:", zh: "快速模板:", ja: "クイックテンプレート:" },
    TranslationRow { pt: "Puxar Global", en: "Pull Global", es: "Traer Global", zh: "导入全局", ja: "グローバル読込" },
    TranslationRow { pt: "Eco AFK", en: "Eco AFK", es: "Eco AFK", zh: "省电挂机", ja: "エコ AFK" },
    TranslationRow { pt: "Farm Leve", en: "Light Farm", es: "Farm Ligero", zh: "轻量挂机", ja: "軽量ファーム" },
    TranslationRow { pt: "FPS, Gráficos, Som, Câmera & Jogo", en: "FPS, Graphics, Audio, Camera & Game", es: "FPS, Gráficos, Sonido, Cámara y Juego", zh: "帧率、画质、音量、镜头与游戏", ja: "FPS・画質・音量・カメラ・ゲーム" },
    TranslationRow { pt: "Opções, Overlay HUD, AFK & Otimizações", en: "Options, HUD Overlay, AFK & Tweaks", es: "Opciones, Overlay HUD, AFK y Mejoras", zh: "选项、悬浮 HUD、防挂机与优化", ja: "オプション・HUD・AFK・最適化" },
    TranslationRow { pt: "Overlay, Modo Eco, AFK & Janela", en: "Overlay, Eco Mode, AFK & Window", es: "Overlay, Modo Eco, AFK y Ventana", zh: "悬浮层、省电、防挂机与窗口", ja: "オーバーレイ・エコ・AFK・ウィンドウ" },
    TranslationRow { pt: "Otimizações de CPU, GPU & FastFlags", en: "CPU, GPU & FastFlags Optimizations", es: "Optimizaciones de CPU, GPU y FastFlags", zh: "CPU、GPU 与 FastFlags 优化", ja: "CPU・GPU・FastFlags 最適化" },
    TranslationRow { pt: "Modo Económico AFK (Ultra Economia)", en: "Eco AFK Mode (Ultra Low Power)", es: "Modo Económico AFK (Ultra Ahorro)", zh: "省电挂机模式 (超低功耗)", ja: "エコ AFK モード (超省電力)" },
    TranslationRow { pt: "Ativar Overlay de Desempenho (HUD)", en: "Enable Performance Overlay (HUD)", es: "Activar Overlay de Rendimiento (HUD)", zh: "启用性能监控悬浮窗 (HUD)", ja: "パフォーマンス HUD を有効化" },
    TranslationRow { pt: "Anti-AFK Ativo nas Contas", en: "Anti-AFK Active on Accounts", es: "Anti-AFK Activo en las Cuentas", zh: "在账号上启用防挂机", ja: "アカウントで AFK 防止を有効化" },
    TranslationRow { pt: "Baixo Uso de CPU (EcoQoS)", en: "Low CPU Usage (EcoQoS)", es: "Bajo Uso de CPU (EcoQoS)", zh: "低 CPU 占用 (EcoQoS)", ja: "低 CPU 使用率 (EcoQoS)" },
    TranslationRow { pt: "Baixo Uso de GPU (Ultra Leve)", en: "Low GPU Usage (Ultra Lite)", es: "Bajo Uso de GPU (Ultra Ligero)", zh: "低 GPU 占用 (极致轻量)", ja: "低 GPU 使用率 (超軽量)" },
    TranslationRow { pt: "ID ou Link do Jogo (Opcional — iniciar direto)", en: "Game ID or Link (Optional — auto-join)", es: "ID o Enlace del Juego (Opcional — entrar directo)", zh: "游戏 ID 或链接 (可选 — 直接进入)", ja: "ゲーム ID / リンク (任意・自動参加)" },
    TranslationRow { pt: "Resumo do Perfil em Edição", en: "Profile Summary Preview", es: "Resumen del Perfil en Edición", zh: "当前配置预览", ja: "編集中のプロファイル概要" },
    TranslationRow { pt: "Digitar FPS (5–999):", en: "Custom FPS (5–999):", es: "Escribir FPS (5–999):", zh: "自定义帧率 (5–999):", ja: "FPS 指定 (5–999):" },
    TranslationRow { pt: "Padrão", en: "Default", es: "Predet.", zh: "默认", ja: "標準" },
    TranslationRow { pt: "Clássica", en: "Classic", es: "Clásica", zh: "经典", ja: "クラシック" },
    TranslationRow { pt: "Seguir", en: "Follow", es: "Seguir", zh: "跟随", ja: "追従" },
    TranslationRow { pt: "Orbital", en: "Orbital", es: "Orbital", zh: "轨道", ja: "オービタル" },
    TranslationRow { pt: "Global", en: "Global", es: "Global", zh: "全局", ja: "共通" },
    TranslationRow { pt: "Auto", en: "Auto", es: "Auto", zh: "自动", ja: "自動" },
    TranslationRow { pt: "Você ainda não tem nenhum perfil salvo", en: "You don't have any saved profiles yet", es: "Aún no tienes ningún perfil guardado", zh: "你还没有保存任何配置", ja: "保存済みのプロファイルがありません" },
    TranslationRow { pt: "Crie um perfil do zero ou comece em 1 clique por um dos modelos prontos abaixo:", en: "Create a profile from scratch or start in 1 click from a ready template below:", es: "Crea un perfil desde cero o empieza en 1 clic con una de las plantillas:", zh: "从零创建配置，或点击下方模板一键开始:", ja: "新規作成するか、下のテンプレートからワンクリックで始めましょう:" },
    TranslationRow { pt: "Abrir no Editor →", en: "Open in Editor →", es: "Abrir en Editor →", zh: "在编辑器中打开 →", ja: "エディタで開く →" },
    TranslationRow { pt: "Nenhuma conta usando ainda", en: "No accounts using this yet", es: "Ninguna cuenta usándolo aún", zh: "暂无账号使用", ja: "使用中のアカウントなし" },

    // Anti-AFK tab
    TranslationRow { pt: "Proteção Anti-AFK (Impedir Desconexão)", en: "Anti-AFK Protection (Prevent Idle Kick)", es: "Protección Anti-AFK (Evitar Desconexión)", zh: "防挂机保护 (防止超时踢出)", ja: "AFK 防止保護 (放置切断を防止)" },
    TranslationRow { pt: "Testar Pulso Agora", en: "Test Pulse Now", es: "Probar Pulso Ahora", zh: "立即测试脉冲", ja: "今すぐテスト" },
    TranslationRow { pt: "Configurações do Anti-AFK", en: "Anti-AFK Settings", es: "Ajustes de Anti-AFK", zh: "防挂机设置", ja: "AFK 防止設定" },
    TranslationRow { pt: "Janelas Monitoradas (Anti-AFK Individual)", en: "Monitored Windows (Per-Window Anti-AFK)", es: "Ventanas Monitoreadas (Anti-AFK Individual)", zh: "已监控窗口 (单窗口防挂机)", ja: "監視中ウィンドウ (個別 AFK 防止)" },

    // Performance tab
    TranslationRow { pt: "Monitor de Desempenho", en: "Performance Monitor", es: "Monitor de Rendimiento", zh: "性能监控", ja: "パフォーマンスモニター" },
    TranslationRow { pt: "Painel & Contas", en: "Dashboard & Accounts", es: "Panel y Cuentas", zh: "面板与账号", ja: "パネル & アカウント" },
    TranslationRow { pt: "Editor de Overlay", en: "Overlay Editor", es: "Editor de Overlay", zh: "悬浮窗编辑器", ja: "オーバーレイ編集" },
    TranslationRow { pt: "Monitor: ON", en: "Monitor: ON", es: "Monitor: ON", zh: "监控: 开启", ja: "モニター: ON" },
    TranslationRow { pt: "Monitor: OFF", en: "Monitor: OFF", es: "Monitor: OFF", zh: "监控: 关闭", ja: "モニター: OFF" },
    TranslationRow { pt: "FPS (ROBLOX)", en: "FPS (ROBLOX)", es: "FPS (ROBLOX)", zh: "帧率 (ROBLOX)", ja: "FPS (ROBLOX)" },
    TranslationRow { pt: "PLACA DE VÍDEO (GPU)", en: "GRAPHICS CARD (GPU)", es: "TARJETA GRÁFICA (GPU)", zh: "显卡 (GPU)", ja: "グラフィック (GPU)" },
    TranslationRow { pt: "PROCESSADOR (CPU)", en: "PROCESSOR (CPU)", es: "PROCESADOR (CPU)", zh: "处理器 (CPU)", ja: "プロセッサ (CPU)" },
    TranslationRow { pt: "MEMÓRIA RAM", en: "MEMORY (RAM)", es: "MEMORIA RAM", zh: "内存 (RAM)", ja: "メモリ (RAM)" },
    TranslationRow { pt: "Sensores & Estilo do HUD", en: "Sensors & HUD Style", es: "Sensores y Estilo del HUD", zh: "传感器与 HUD 样式", ja: "センサー & HUD スタイル" },
    TranslationRow { pt: "HUD em todas as janelas abertas", en: "HUD on all open windows", es: "HUD en todas las ventanas abiertas", zh: "在所有打开的窗口显示 HUD", ja: "すべてのウィンドウに HUD 表示" },
    TranslationRow { pt: "Monitor Individual por Conta / Janela", en: "Per-Account / Window Monitor", es: "Monitor Individual por Cuenta / Ventana", zh: "按账号 / 窗口单独监控", ja: "アカウント / ウィンドウ別モニター" },
    TranslationRow { pt: "Todas ON", en: "All ON", es: "Todas ON", zh: "全部开启", ja: "すべて ON" },
    TranslationRow { pt: "Todas OFF", en: "All OFF", es: "Todas OFF", zh: "全部关闭", ja: "すべて OFF" },
    TranslationRow { pt: "Editor Visual →", en: "Visual Editor →", es: "Editor Visual →", zh: "可视化编辑器 →", ja: "ビジュアル編集 →" },
    TranslationRow { pt: "Opacidade do painel flutuante", en: "Floating overlay opacity", es: "Opacidad del panel flotante", zh: "悬浮面板不透明度", ja: "フローティング HUD 不透明度" },
    TranslationRow { pt: "FPS (Quadros por segundo)", en: "FPS (Frames per second)", es: "FPS (Cuadros por segundo)", zh: "FPS (每秒帧数)", ja: "FPS (フレームレート)" },
    TranslationRow { pt: "Uso de Placa de Vídeo (GPU %)", en: "GPU Usage (%)", es: "Uso de GPU (%)", zh: "显卡使用率 (GPU %)", ja: "GPU 使用率 (%)" },
    TranslationRow { pt: "Temperatura da Placa de Vídeo (°C)", en: "GPU Temperature (°C)", es: "Temperatura de GPU (°C)", zh: "显卡温度 (°C)", ja: "GPU 温度 (°C)" },
    TranslationRow { pt: "Uso de Processador (CPU %)", en: "CPU Usage (%)", es: "Uso de CPU (%)", zh: "处理器使用率 (CPU %)", ja: "CPU 使用率 (%)" },
    TranslationRow { pt: "Temperatura do Processador (°C)", en: "CPU Temperature (°C)", es: "Temperatura de CPU (°C)", zh: "处理器温度 (°C)", ja: "CPU 温度 (°C)" },
    TranslationRow { pt: "Uso de Memória RAM", en: "RAM Memory Usage", es: "Uso de Memoria RAM", zh: "内存使用量 (RAM)", ja: "RAM メモリ使用量" },

    // NEW App Settings Tab (Tab 7)
    TranslationRow { pt: "Configurações do Aplicativo", en: "Application Settings", es: "Configuración de la Aplicación", zh: "应用程序设置", ja: "アプリケーション設定" },
    TranslationRow { pt: "Idioma, inicialização com o Windows, bandeja do sistema e atualizações.", en: "Language, Windows startup, system tray, and app updates.", es: "Idioma, inicio con Windows, bandeja del sistema y actualizaciones.", zh: "语言选择、开机自启、系统托盘和自动更新。", ja: "言語、Windows 起動設定、システムトレイ、自動アップデート。" },
    TranslationRow { pt: "Idioma da Interface", en: "Interface Language", es: "Idioma de la Interfaz", zh: "界面语言", ja: "表示言語" },
    TranslationRow { pt: "Automático", en: "Automatic", es: "Automático", zh: "自动 (系统)", ja: "自動 (システム)" },
    TranslationRow { pt: "Escolha o idioma do RbxMulti Manager. A tradução é aplicada na hora.", en: "Choose the RbxMulti Manager language. Changes apply immediately.", es: "Elige el idioma de RbxMulti Manager. Se aplica al instante.", zh: "选择 RbxMulti Manager 的显示语言，切换后立即生效。", ja: "RbxMulti Manager の言語を選択します。すぐに反映されます。" },
    TranslationRow { pt: "Inicialização & Bandeja do Sistema", en: "Startup & System Tray", es: "Inicio y Bandeja del Sistema", zh: "开机启动与系统托盘", ja: "起動とシステムトレイ" },
    TranslationRow { pt: "Controle como o RbxMulti Manager inicia junto com o seu computador.", en: "Control how RbxMulti Manager launches when Windows starts.", es: "Controla cómo inicia RbxMulti Manager junto con Windows.", zh: "控制 RbxMulti Manager 随 Windows 启动的方式。", ja: "Windows 起動時の RbxMulti Manager の動作を設定します。" },
    TranslationRow { pt: "Iniciar com o Windows", en: "Start with Windows", es: "Iniciar con Windows", zh: "随 Windows 开机自启", ja: "Windows 起動時に自動起動" },
    TranslationRow { pt: "ATIVADO: inicia automaticamente ao ligar o PC (Registro do Windows)", en: "ENABLED: launches automatically when you sign in to Windows", es: "ACTIVADO: se abre automáticamente al iniciar sesión en Windows", zh: "已开启: 登录 Windows 时自动启动", ja: "有効: Windows ログイン時に自動起動します" },
    TranslationRow { pt: "DESATIVADO: o programa só abre quando você clicar no atalho", en: "DISABLED: only opens when you launch it manually", es: "DESACTIVADO: solo se abre cuando lo ejecutas manualmente", zh: "已关闭: 仅在手动打开时运行", ja: "無効: 手動で起動したときのみ実行します" },
    TranslationRow { pt: "Iniciar Minimizado na Bandeja do Sistema", en: "Start Minimized to System Tray", es: "Iniciar Minimizado en la Bandeja del Sistema", zh: "启动时最小化到系统托盘", ja: "システムトレイに最小化して起動" },
    TranslationRow { pt: "ATIVADO: inicia oculto no ícone da bandeja perto do relógio", en: "ENABLED: starts hidden in the tray icon near the clock", es: "ACTIVADO: inicia oculto en el icono junto al reloj", zh: "已开启: 启动后隐藏在右下角托盘图标中", ja: "有効: 時計横のトレイアイコンに隠して起動します" },
    TranslationRow { pt: "DESATIVADO: abre a janela principal normalmente ao iniciar", en: "DISABLED: opens the main window normally on startup", es: "DESACTIVADO: abre la ventana principal normalmente", zh: "已关闭: 启动时正常显示主窗口", ja: "無効: 起動時にメインウィンドウを表示します" },
    TranslationRow { pt: "Minimizar para a Bandeja Agora", en: "Minimize to Tray Now", es: "Minimizar a la Bandeja Ahora", zh: "立即最小化到托盘", ja: "今すぐトレイに最小化" },
    TranslationRow { pt: "Atualizações do Aplicativo", en: "Application Updates", es: "Actualizaciones de la Aplicación", zh: "应用更新", ja: "アプリのアップデート" },
    TranslationRow { pt: "Verifique novas versões no GitHub, ative atualizações automáticas ou fixe uma versão.", en: "Check GitHub for new releases, enable auto-updates, or pin a specific version.", es: "Comprueba nuevas versiones en GitHub, activa actualizaciones automáticas o fija una versión.", zh: "检查 GitHub 新版本、开启自动更新或锁定指定版本。", ja: "GitHub で新版を確認し、自動更新やバージョン固定を設定できます。" },
    TranslationRow { pt: "Verificar Atualizações", en: "Check for Updates", es: "Buscar Actualizaciones", zh: "检查更新", ja: "アップデート確認" },
    TranslationRow { pt: "Verificando...", en: "Checking...", es: "Buscando...", zh: "检查中...", ja: "確認中..." },
    TranslationRow { pt: "Atualizações Automáticas", en: "Automatic Updates", es: "Actualizaciones Automáticas", zh: "自动更新", ja: "自動アップデート" },
    TranslationRow { pt: "ATIVADO: busca e mantém o aplicativo sempre na versão mais recente", en: "ENABLED: automatically checks and keeps the app on the latest release", es: "ACTIVADO: mantiene la aplicación siempre en la versión más reciente", zh: "已开启: 自动检查并保持应用为最新版本", ja: "有効: 常に最新バージョンを自動確認・維持します" },
    TranslationRow { pt: "DESATIVADO: atualizações automáticas pausadas (ou versão fixa selecionada)", en: "DISABLED: automatic updates paused (or pinned to a specific version)", es: "DESACTIVADO: actualizaciones automáticas pausadas (o versión fijada)", zh: "已关闭: 自动更新已暂停 (或已锁定特定版本)", ja: "無効: 自動更新を停止中 (または特定バージョン固定)" },
    TranslationRow { pt: "Versão do Aplicativo (Selecionar Versão)", en: "App Version (Choose Version)", es: "Versión de la Aplicación (Elegir Versión)", zh: "应用版本 (选择版本)", ja: "アプリバージョン (バージョン選択)" },
    TranslationRow { pt: "Mais recente (Automático)", en: "Latest (Automatic)", es: "Más reciente (Automático)", zh: "最新版本 (自动)", ja: "最新版 (自動)" },
    TranslationRow { pt: "Escolher uma versão específica desliga automaticamente as atualizações automáticas.", en: "Choosing a specific version automatically disables automatic updates.", es: "Elegir una versión específica desactiva automáticamente las actualizaciones automáticas.", zh: "选择特定版本时会自动关闭自动更新。", ja: "特定のバージョンを選ぶと自動アップデートは自動的にオフになります。" },
    TranslationRow { pt: "Instalar Versão Selecionada", en: "Install Selected Version", es: "Instalar Versión Seleccionada", zh: "安装所选版本", ja: "選択バージョンをインストール" },
    TranslationRow { pt: "Baixando...", en: "Downloading...", es: "Descargando...", zh: "下载中...", ja: "ダウンロード中..." },
    TranslationRow { pt: "Repositório GitHub (dono/repo):", en: "GitHub Repository (owner/repo):", es: "Repositorio GitHub (usuario/repo):", zh: "GitHub 仓库 (owner/repo):", ja: "GitHub リポジトリ (owner/repo):" },
    TranslationRow { pt: "Versão Instalada:", en: "Installed Version:", es: "Versión Instalada:", zh: "当前版本:", ja: "現在のバージョン:" },
    TranslationRow { pt: "Modo de Armazenamento:", en: "Storage Mode:", es: "Modo de Almacenamiento:", zh: "存储模式:", ja: "保存モード:" },
    TranslationRow { pt: "Portátil (pasta local data\\)", en: "Portable (local data\\ folder)", es: "Portátil (carpeta local data\\)", zh: "便携版 (本地 data\\ 目录)", ja: "ポータブル版 (ローカル data\\)" },
    TranslationRow { pt: "Instalado (%APPDATA%)", en: "Installed (%APPDATA%)", es: "Instalado (%APPDATA%)", zh: "安装版 (%APPDATA%)", ja: "インストール版 (%APPDATA%)" },
    TranslationRow { pt: "Baixar / Instalar", en: "Install", es: "Instalar", zh: "安装", ja: "導入" },
    TranslationRow { pt: "Selecionada", en: "Selected", es: "Seleccionada", zh: "已选择", ja: "選択中" },
    TranslationRow { pt: "Escolher", en: "Select", es: "Elegir", zh: "选择", ja: "選択" },
    TranslationRow { pt: "Atual", en: "Current", es: "Actual", zh: "当前", ja: "現在" },
    TranslationRow { pt: "Desativar Atualizações", en: "Disable Updates", es: "Desactivar Actualizaciones", zh: "关闭更新", ja: "更新を無効化" },
];

fn lookup_map() -> &'static HashMap<&'static str, &'static TranslationRow> {
    static MAP: OnceLock<HashMap<&'static str, &'static TranslationRow>> = OnceLock::new();
    MAP.get_or_init(|| {
        let mut m = HashMap::with_capacity(ROWS.len() * 2);
        for row in ROWS {
            m.insert(row.pt, row);
        }
        m
    })
}

pub fn cjk_charset_for(lang: AppLanguage) -> Vec<char> {
    let mut chars: Vec<char> =
        " !\"#$%&'()*+,-./0123456789:;<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[\\]^_`abcdefghijklmnopqrstuvwxyz{|}~áàâãéêíóôõúçüñ¿¡ÁÀÂÃÉÊÍÓÔÕÚÇÜÑ•—°…–↖↑↗←→↙↓↘▲▼（）【】「」『』、。，．：；！？"
            .chars()
            .collect();
    for row in ROWS {
        let s = match lang {
            AppLanguage::Zh => row.zh,
            AppLanguage::Ja => row.ja,
            _ => "",
        };
        for c in s.chars() {
            chars.push(c);
        }
    }
    // Dynamic fragments used in pattern translations for Zh/Ja
    let extra = match lang {
        AppLanguage::Zh => "中文简体日本語目标帧率实例运行中已保存账号配置使用中画质音量灵敏度自动默认静音全局窗口镜头点击选择更新版本最新已固定可用连接失败成功已安装重启托盘启动打开退出状态传感器性能监控防挂机省电",
        AppLanguage::Ja => "中文简体日本語目標フレームレート実行中インスタンス保存済みアカウントプロファイル使用中画質音量感度自動標準ミュート共通ウィンドウカメラクリック選択更新バージョン最新固定利用可能接続失敗成功導入済再起動トレイ起動開く終了状態センサー性能監視防止エコ",
        _ => "中文简体日本語",
    };
    for c in extra.chars() {
        chars.push(c);
    }
    chars.sort_unstable();
    chars.dedup();
    chars
}

pub fn pick_lang<'a>(
    lang: AppLanguage,
    pt: &'a str,
    en: &'a str,
    es: &'a str,
    zh: &'a str,
    ja: &'a str,
) -> &'a str {
    match lang.resolved() {
        AppLanguage::Pt => pt,
        AppLanguage::En | AppLanguage::Auto => en,
        AppLanguage::Es => es,
        AppLanguage::Zh => zh,
        AppLanguage::Ja => ja,
    }
}

pub fn tr<'a>(lang: AppLanguage, pt_text: &'a str) -> Cow<'a, str> {
    let lang = lang.resolved();
    if lang == AppLanguage::Pt || pt_text.is_empty() {
        return Cow::Borrowed(pt_text);
    }
    if let Some(row) = lookup_map().get(pt_text) {
        let out = match lang {
            AppLanguage::Pt => row.pt,
            AppLanguage::En | AppLanguage::Auto => row.en,
            AppLanguage::Es => row.es,
            AppLanguage::Zh => row.zh,
            AppLanguage::Ja => row.ja,
        };
        return Cow::Borrowed(out);
    }

    if let Some(rest) = pt_text.strip_prefix("Detectado no sistema: ") {
        return Cow::Owned(match lang {
            AppLanguage::En => format!("Detected from system: {}", rest),
            AppLanguage::Es => format!("Detectado del sistema: {}", rest),
            AppLanguage::Zh => format!("系统检测到: {}", rest),
            AppLanguage::Ja => format!("システム検出: {}", rest),
            _ => pt_text.to_string(),
        });
    }

    // Dynamic prefix/suffix pattern translations so numbers, usernames, and live metrics stay intact
    if let Some(rest) = pt_text.strip_prefix("Instâncias: ") {
        let n = rest.trim_end_matches(" abertas").trim();
        return Cow::Owned(match lang {
            AppLanguage::En => format!("Instances: {} open", n),
            AppLanguage::Es => format!("Instancias: {} abiertas", n),
            AppLanguage::Zh => format!("实例: {} 运行中", n),
            AppLanguage::Ja => format!("起動中: {} ウィンドウ", n),
            _ => pt_text.to_string(),
        });
    }
    if let Some(rest) = pt_text.strip_prefix("FPS: ") {
        if let Some(num) = rest.strip_suffix(" alvo") {
            return Cow::Owned(match lang {
                AppLanguage::En => format!("FPS: {} target", num),
                AppLanguage::Es => format!("FPS: {} objetivo", num),
                AppLanguage::Zh => format!("帧率: {} 目标", num),
                AppLanguage::Ja => format!("FPS: {} 目標", num),
                _ => pt_text.to_string(),
            });
        }
    }
    if let Some(rest) = pt_text.strip_prefix("Contas salvas: ") {
        return Cow::Owned(match lang {
            AppLanguage::En => format!("Saved accounts: {}", rest),
            AppLanguage::Es => format!("Cuentas guardadas: {}", rest),
            AppLanguage::Zh => format!("已保存账号: {}", rest),
            AppLanguage::Ja => format!("保存済みアカウント: {}", rest),
            _ => pt_text.to_string(),
        });
    }
    if let Some(rest) = pt_text.strip_prefix("Abrir Selecionadas (") {
        let num = rest.trim_end_matches(')');
        return Cow::Owned(match lang {
            AppLanguage::En => format!("Launch Selected ({})", num),
            AppLanguage::Es => format!("Abrir Seleccionadas ({})", num),
            AppLanguage::Zh => format!("启动所选 ({})", num),
            AppLanguage::Ja => format!("選択を起動 ({})", num),
            _ => pt_text.to_string(),
        });
    }
    if let Some(rest) = pt_text.strip_prefix("Meus Perfis (") {
        let num = rest.trim_end_matches(')');
        return Cow::Owned(match lang {
            AppLanguage::En => format!("My Profiles ({})", num),
            AppLanguage::Es => format!("Mis Perfiles ({})", num),
            AppLanguage::Zh => format!("我的配置 ({})", num),
            AppLanguage::Ja => format!("マイプロファイル ({})", num),
            _ => pt_text.to_string(),
        });
    }
    if let Some(rest) = pt_text.strip_prefix("Meus Perfis Criados (") {
        let num = rest.trim_end_matches(')');
        return Cow::Owned(match lang {
            AppLanguage::En => format!("My Created Profiles ({})", num),
            AppLanguage::Es => format!("Mis Perfiles Creados ({})", num),
            AppLanguage::Zh => format!("已创建的配置 ({})", num),
            AppLanguage::Ja => format!("作成済みプロファイル ({})", num),
            _ => pt_text.to_string(),
        });
    }
    if let Some(rest) = pt_text.strip_prefix("Perfil: ") {
        return Cow::Owned(match lang {
            AppLanguage::En => format!("Profile: {}", rest),
            AppLanguage::Es => format!("Perfil: {}", rest),
            AppLanguage::Zh => format!("配置: {}", rest),
            AppLanguage::Ja => format!("プロファイル: {}", rest),
            _ => pt_text.to_string(),
        });
    }
    if let Some(rest) = pt_text.strip_prefix("Aplicar (") {
        let num = rest.trim_end_matches(')');
        return Cow::Owned(match lang {
            AppLanguage::En => format!("Apply ({})", num),
            AppLanguage::Es => format!("Aplicar ({})", num),
            AppLanguage::Zh => format!("应用 ({})", num),
            AppLanguage::Ja => format!("適用 ({})", num),
            _ => pt_text.to_string(),
        });
    }
    if let Some(rest) = pt_text.strip_prefix("Nível ") {
        return Cow::Owned(match lang {
            AppLanguage::En => format!("Level {}", rest),
            AppLanguage::Es => format!("Nivel {}", rest),
            AppLanguage::Zh => format!("等级 {}", rest),
            AppLanguage::Ja => format!("レベル {}", rest),
            _ => pt_text.to_string(),
        });
    }
    if let Some(rest) = pt_text.strip_prefix("Limitador de FPS do Perfil: ") {
        return Cow::Owned(match lang {
            AppLanguage::En => format!("Profile FPS Limit: {}", rest.replace("Usar Global", "Use Global")),
            AppLanguage::Es => format!("Límite FPS del Perfil: {}", rest.replace("Usar Global", "Usar Global")),
            AppLanguage::Zh => format!("配置帧率上限: {}", rest.replace("Usar Global", "使用全局")),
            AppLanguage::Ja => format!("プロファイル FPS 上限: {}", rest.replace("Usar Global", "共通設定")),
            _ => pt_text.to_string(),
        });
    }
    if let Some(rest) = pt_text.strip_prefix("Modo de Câmera: ") {
        let m = tr(lang, rest);
        return Cow::Owned(match lang {
            AppLanguage::En => format!("Camera Mode: {}", m),
            AppLanguage::Es => format!("Modo de Cámara: {}", m),
            AppLanguage::Zh => format!("镜头模式: {}", m),
            AppLanguage::Ja => format!("カメラモード: {}", m),
            _ => pt_text.to_string(),
        });
    }
    if let Some(rest) = pt_text.strip_prefix("API Gráfica: ") {
        let m = rest.replace("Automático", pick_lang(lang, "Automático", "Automatic", "Automático", "自动", "自動"));
        return Cow::Owned(match lang {
            AppLanguage::En => format!("Graphics API: {}", m),
            AppLanguage::Es => format!("API Gráfica: {}", m),
            AppLanguage::Zh => format!("图形 API: {}", m),
            AppLanguage::Ja => format!("グラフィック API: {}", m),
            _ => pt_text.to_string(),
        });
    }
    if let Some(rest) = pt_text.strip_prefix("Resolução: ") {
        let m = rest.replace("Padrão (Automático)", pick_lang(lang, "Padrão (Automático)", "Default (Automatic)", "Predeterminada (Automático)", "默认 (自动)", "標準 (自動)"));
        return Cow::Owned(match lang {
            AppLanguage::En => format!("Resolution: {}", m),
            AppLanguage::Es => format!("Resolución: {}", m),
            AppLanguage::Zh => format!("分辨率: {}", m),
            AppLanguage::Ja => format!("解像度: {}", m),
            _ => pt_text.to_string(),
        });
    }
    if let Some(rest) = pt_text.strip_prefix("Resolução Geral: ") {
        let m = rest.replace("Padrão (Automático)", pick_lang(lang, "Padrão (Automático)", "Default (Automatic)", "Predeterminada (Automático)", "默认 (自动)", "標準 (自動)"));
        return Cow::Owned(match lang {
            AppLanguage::En => format!("Global Resolution: {}", m),
            AppLanguage::Es => format!("Resolución General: {}", m),
            AppLanguage::Zh => format!("全局分辨率: {}", m),
            AppLanguage::Ja => format!("共通解像度: {}", m),
            _ => pt_text.to_string(),
        });
    }
    if let Some(rest) = pt_text.strip_prefix("Em uso (") {
        return Cow::Owned(match lang {
            AppLanguage::En => format!("In use ({}", rest),
            AppLanguage::Es => format!("En uso ({}", rest),
            AppLanguage::Zh => format!("使用中 ({}", rest),
            AppLanguage::Ja => format!("使用中 ({}", rest),
            _ => pt_text.to_string(),
        });
    }
    if let Some(rest) = pt_text.strip_prefix("Mudo (") {
        return Cow::Owned(match lang {
            AppLanguage::En => format!("Muted ({}", rest),
            AppLanguage::Es => format!("Silencio ({}", rest),
            AppLanguage::Zh => format!("静音 ({}", rest),
            AppLanguage::Ja => format!("ミュート ({}", rest),
            _ => pt_text.to_string(),
        });
    }
    if pt_text.ends_with(" conta(s) selecionada(s)") {
        let n = pt_text.trim_end_matches(" conta(s) selecionada(s)");
        return Cow::Owned(match lang {
            AppLanguage::En => format!("{} account(s) selected", n),
            AppLanguage::Es => format!("{} cuenta(s) seleccionada(s)", n),
            AppLanguage::Zh => format!("已选择 {} 个账号", n),
            AppLanguage::Ja => format!("{} 件のアカウント選択中", n),
            _ => pt_text.to_string(),
        });
    }
    if let Some(rest) = pt_text.strip_prefix("Filtro: ") {
        return Cow::Owned(match lang {
            AppLanguage::En => format!("Filter: {}", rest),
            AppLanguage::Es => format!("Filtro: {}", rest),
            AppLanguage::Zh => format!("筛选: {}", rest),
            AppLanguage::Ja => format!("フィルター: {}", rest),
            _ => pt_text.to_string(),
        });
    }
    if let Some(rest) = pt_text.strip_prefix("Sensores (") {
        return Cow::Owned(match lang {
            AppLanguage::En => format!("Sensors ({}", rest),
            AppLanguage::Es => format!("Sensores ({}", rest),
            AppLanguage::Zh => format!("传感器 ({}", rest),
            AppLanguage::Ja => format!("センサー ({}", rest),
            _ => pt_text.to_string(),
        });
    }
    if let Some(rest) = pt_text.strip_prefix("Anti-AFK: ") {
        return Cow::Owned(match lang {
            AppLanguage::Zh => format!("防挂机: {}", rest),
            AppLanguage::Ja => format!("AFK防止: {}", rest),
            _ => pt_text.to_string(),
        });
    }
    if let Some(rest) = pt_text.strip_prefix("Configurações da Conta • ") {
        return Cow::Owned(match lang {
            AppLanguage::En => format!("Account Settings • {}", rest),
            AppLanguage::Es => format!("Configuración de Cuenta • {}", rest),
            AppLanguage::Zh => format!("账号设置 • {}", rest),
            AppLanguage::Ja => format!("アカウント設定 • {}", rest),
            _ => pt_text.to_string(),
        });
    }

    Cow::Borrowed(pt_text)
}
