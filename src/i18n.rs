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
    TranslationRow { pt: "Painel & Contas", en: "Dashboard", es: "Panel y Cuentas", zh: "面板与账号", ja: "パネル" },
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

    // Multi-Instance tab (complete coverage)
    TranslationRow { pt: "Motor de Múltiplas Instâncias do Roblox", en: "Roblox Multi-Instance Engine", es: "Motor de Múltiples Instancias de Roblox", zh: "Roblox 多开引擎", ja: "Roblox マルチインスタンスエンジン" },
    TranslationRow { pt: "Mantém os handles de singleton no Windows para permitir várias contas abertas.", en: "Holds Windows singleton handles so multiple Roblox accounts can run at once.", es: "Mantiene los handles singleton en Windows para permitir varias cuentas abiertas.", zh: "保持 Windows 单例句柄以允许同时运行多个 Roblox 账号。", ja: "Windows のシングルトンハンドルを保持し、複数アカウントの同時起動を可能にします。" },
    TranslationRow { pt: "Ative antes de iniciar a primeira instância do Roblox para evitar conflitos.", en: "Enable before launching the first Roblox instance to prevent conflicts.", es: "Actívalo antes de iniciar la primera instancia de Roblox para evitar conflictos.", zh: "请在启动第一个 Roblox 实例之前开启，以避免冲突。", ja: "競合を防ぐため、最初の Roblox を起動する前に有効にしてください。" },
    TranslationRow { pt: "Intervalo entre contas ao abrir", en: "Delay between account launches", es: "Intervalo entre cuentas al abrir", zh: "账号启动间隔", ja: "アカウント起動間隔" },
    TranslationRow { pt: "Cliente Roblox Detectado", en: "Detected Roblox Client", es: "Cliente Roblox Detectado", zh: "已检测到的 Roblox 客户端", ja: "検出された Roblox クライアント" },
    TranslationRow { pt: "RobloxPlayerBeta.exe não encontrado automaticamente (usará protocolo).", en: "RobloxPlayerBeta.exe not found automatically (will use protocol launch).", es: "RobloxPlayerBeta.exe no encontrado automáticamente (usará protocolo).", zh: "未自动找到 RobloxPlayerBeta.exe（将使用协议启动）。", ja: "RobloxPlayerBeta.exe が見つかりません（プロトコルで起動します）。" },
    TranslationRow { pt: "Reescanear", en: "Rescan", es: "Reescanear", zh: "重新扫描", ja: "再スキャン" },
    TranslationRow { pt: "Atualizar Roblox", en: "Update Roblox", es: "Actualizar Roblox", zh: "更新 Roblox", ja: "Roblox 更新" },
    TranslationRow { pt: "Atualizando...", en: "Updating...", es: "Actualizando...", zh: "更新中...", ja: "更新中..." },
    TranslationRow { pt: "Desatualizado", en: "Outdated", es: "Desactualizado", zh: "已过时", ja: "古いバージョン" },
    TranslationRow { pt: "Atualizado", en: "Up to date", es: "Actualizado", zh: "已是最新", ja: "最新" },
    TranslationRow { pt: "Organizar em Grade", en: "Tile in Grid", es: "Organizar en Cuadrícula", zh: "网格排列", ja: "グリッド整列" },
    TranslationRow { pt: "Ativar automaticamente ao abrir", en: "Auto-enable on startup", es: "Activar automáticamente al abrir", zh: "启动时自动开启多开", ja: "起動時に自動で有効化" },
    TranslationRow { pt: "Habilita o mutex assim que o programa inicia", en: "Enables the multi-instance mutex as soon as the app launches", es: "Activa el mutex en cuanto se abre el programa", zh: "打开程序时自动启用多开互斥锁", ja: "アプリ起動と同時にマルチ起動ロックを有効化" },
    TranslationRow { pt: "CPU baixa em segundo plano", en: "Low background CPU", es: "CPU baja en segundo plano", zh: "后台窗口低 CPU 占用", ja: "バックグラウンド低 CPU" },
    TranslationRow { pt: "Reduz prioridade das janelas secundárias do Roblox", en: "Lowers CPU priority on background Roblox windows", es: "Reduce la prioridad de las ventanas secundarias de Roblox", zh: "降低后台 Roblox 窗口的 CPU 优先级", ja: "バックグラウンドの Roblox 優先度を下げます" },
    TranslationRow { pt: "Compactar 480x320", en: "Compact 480x320", es: "Compactar 480x320", zh: "缩放 480x320", ja: "480x320 縮小" },
    TranslationRow { pt: "CPU Baixa Todas", en: "Low CPU All", es: "CPU Baja Todas", zh: "全部低 CPU", ja: "すべて低 CPU" },
    TranslationRow { pt: "Min.", en: "Min.", es: "Min.", zh: "最小化", ja: "最小化" },
    TranslationRow { pt: "Nenhuma janela RobloxPlayerBeta.exe aberta no momento.", en: "No RobloxPlayerBeta.exe windows are currently open.", es: "No hay ventanas de RobloxPlayerBeta.exe abiertas en este momento.", zh: "当前没有运行中的 RobloxPlayerBeta.exe 窗口。", ja: "現在開いている RobloxPlayerBeta.exe ウィンドウはありません。" },
    TranslationRow { pt: "Selecione contas na aba 'Contas & Login' e clique em 'Abrir Selecionadas'.", en: "Select accounts in the 'Accounts & Login' tab and click 'Launch Selected'.", es: "Selecciona cuentas en 'Cuentas y Login' y haz clic en 'Abrir Seleccionadas'.", zh: "在“账号与登录”标签页选择账号并点击“启动所选”。", ja: "「アカウント」タブでアカウントを選び「選択を起動」をクリックしてください。" },
    TranslationRow { pt: "Mostrar", en: "Show", es: "Mostrar", zh: "显示", ja: "表示" },
    TranslationRow { pt: "Mostrando", en: "Showing", es: "Mostrando", zh: "显示中", ja: "表示中" },
    TranslationRow { pt: "Ativa!", en: "Active!", es: "¡Activa!", zh: "已置顶!", ja: "表示中!" },
    TranslationRow { pt: "CPU: Normal", en: "CPU: Normal", es: "CPU: Normal", zh: "CPU: 正常", ja: "CPU: 標準" },
    TranslationRow { pt: "CPU: Baixa", en: "CPU: Low", es: "CPU: Baja", zh: "CPU: 低优先", ja: "CPU: 低優先" },
    TranslationRow { pt: "Jogar", en: "Play", es: "Jugar", zh: "游玩", ja: "プレイ" },
    TranslationRow { pt: "Usar", en: "Use", es: "Usar", zh: "使用", ja: "使用" },

    // FPS Limiter tab (complete coverage)
    TranslationRow { pt: "Limitador e Desbloqueador de FPS", en: "FPS Limiter & Unlocker", es: "Limitador y Desbloqueador de FPS", zh: "帧率限制与解锁器", ja: "FPS リミッター＆アンロッカー" },
    TranslationRow { pt: "Define o limite de FPS no Roblox para economizar GPU/CPU ou liberar quadros.", en: "Sets the Roblox FPS cap to save GPU/CPU or unlock high framerates.", es: "Define el límite de FPS en Roblox para ahorrar GPU/CPU o desbloquear cuadros.", zh: "设置 Roblox 帧率上限以节省 GPU/CPU 或解锁更高帧率。", ja: "Roblox の FPS 上限を設定し、GPU/CPU 負荷の軽減や高フレームレート化を行います。" },
    TranslationRow { pt: "Ativar Controle de FPS", en: "Enable FPS Control", es: "Activar Control de FPS", zh: "启用帧率控制", ja: "FPS 制御を有効化" },
    TranslationRow { pt: "Aplica o limite alvo ao salvar nas configurações do Roblox", en: "Applies the target limit when saving Roblox settings", es: "Aplica el límite objetivo al guardar en la configuración de Roblox", zh: "保存 Roblox 设置时应用目标帧率上限", ja: "Roblox 設定の保存時に目標フレームレートを適用します" },
    TranslationRow { pt: "ILIMITADO (999)", en: "UNLIMITED (999)", es: "ILIMITADO (999)", zh: "无限制 (999)", ja: "無制限 (999)" },
    TranslationRow { pt: "Ajuste fino de FPS (5 a 240)", en: "Fine-tune FPS (5 to 240)", es: "Ajuste fino de FPS (5 a 240)", zh: "帧率微调 (5 至 240)", ja: "FPS 微調整 (5〜240)" },
    TranslationRow { pt: "Presets Rápidos:", en: "Quick Presets:", es: "Presets Rápidos:", zh: "快速预设:", ja: "クイックプリセット:" },
    TranslationRow { pt: "10 Eco AFK", en: "10 Eco AFK", es: "10 Eco AFK", zh: "10 省电挂机", ja: "10 エコAFK" },
    TranslationRow { pt: "24 Leve", en: "24 Lite", es: "24 Ligero", zh: "24 轻量", ja: "24 軽量" },
    TranslationRow { pt: "30 Multi", en: "30 Multi", es: "30 Multi", zh: "30 多开", ja: "30 マルチ" },
    TranslationRow { pt: "60 Padrão", en: "60 Standard", es: "60 Estándar", zh: "60 标准", ja: "60 標準" },
    TranslationRow { pt: "120 Fluido", en: "120 Smooth", es: "120 Fluido", zh: "120 流畅", ja: "120 滑らか" },
    TranslationRow { pt: "Ilimitado", en: "Unlimited", es: "Ilimitado", zh: "无限制", ja: "無制限" },
    TranslationRow { pt: "FPS Personalizado:", en: "Custom FPS:", es: "FPS Personalizado:", zh: "自定义帧率:", ja: "カスタム FPS:" },
    TranslationRow { pt: "Digite (5 a 999)...", en: "Enter (5 to 999)...", es: "Escribe (5 a 999)...", zh: "输入 (5 至 999)...", ja: "入力 (5〜999)..." },
    TranslationRow { pt: "Definir", en: "Set", es: "Definir", zh: "设置", ja: "設定" },
    TranslationRow { pt: "Desbloquear teto acima de 240 FPS", en: "Unlock cap above 240 FPS", es: "Desbloquear límite sobre 240 FPS", zh: "解锁 240 FPS 以上上限", ja: "240 FPS 以上の上限を解除" },
    TranslationRow { pt: "Define FFlagTaskSchedulerLimitTargetFpsTo2402 = false", en: "Sets FFlagTaskSchedulerLimitTargetFpsTo2402 = false", es: "Establece FFlagTaskSchedulerLimitTargetFpsTo2402 = false", zh: "设置 FFlagTaskSchedulerLimitTargetFpsTo2402 = false", ja: "FFlagTaskSchedulerLimitTargetFpsTo2402 = false を設定" },
    TranslationRow { pt: "Prioridade de CPU reduzida em segundo plano", en: "Lower background CPU priority", es: "Prioridad de CPU reducida en segundo plano", zh: "降低后台窗口 CPU 优先级", ja: "バックグラウンドの CPU 優先度を低下" },
    TranslationRow { pt: "Mantém janelas extras em BELOW_NORMAL sem afetar a janela ativa", en: "Keeps extra windows at BELOW_NORMAL without affecting the active window", es: "Mantiene ventanas extra en BELOW_NORMAL sin afectar la ventana activa", zh: "将多余窗口设为 BELOW_NORMAL，不影响当前活动窗口", ja: "アクティブウィンドウに影響せず他ウィンドウを BELOW_NORMAL に保ちます" },
    TranslationRow { pt: "Aplicar Limite de FPS no Roblox Agora", en: "Apply FPS Limit to Roblox Now", es: "Aplicar Límite de FPS en Roblox Ahora", zh: "立即应用帧率上限到 Roblox", ja: "今すぐ Roblox に FPS 上限を適用" },
    TranslationRow { pt: "Estimativa Ajustada ao Seu PC", en: "Estimate Tuned to Your PC", es: "Estimación Ajustada a tu PC", zh: "适配你电脑的负载估算", ja: "お使いの PC 向けの負荷推定" },
    TranslationRow { pt: "FPS Real (ETW)", en: "Real FPS (ETW)", es: "FPS Real (ETW)", zh: "实时帧率 (ETW)", ja: "実測 FPS (ETW)" },
    TranslationRow { pt: "Alvo de FPS", en: "Target FPS", es: "FPS Objetivo", zh: "目标帧率", ja: "目標 FPS" },
    TranslationRow { pt: "• Em 'Contas -> Config', ajuste FPS individual por conta.", en: "• In 'Accounts -> Config', set individual FPS per account.", es: "• En 'Cuentas -> Config', ajusta FPS individual por cuenta.", zh: "• 在“账号 -> 设置”中可为每个账号单独调整帧率。", ja: "• 「アカウント -> 設定」でアカウント別の FPS を調整できます。" },

    // Roblox Config & Profiles subtitles (complete coverage)
    TranslationRow { pt: "Grava em ClientSettings\\ClientAppSettings.json preservando flags.", en: "Writes to ClientSettings\\ClientAppSettings.json while preserving existing flags.", es: "Guarda en ClientSettings\\ClientAppSettings.json preservando las flags.", zh: "写入 ClientSettings\\ClientAppSettings.json 并保留现有 Flags。", ja: "既存のフラグを保持しつつ ClientSettings\\ClientAppSettings.json に保存します。" },
    TranslationRow { pt: "No arquivo do Roblox: ATIVO (ControlMode = 1)", en: "In Roblox config file: ACTIVE (ControlMode = 1)", es: "En el archivo de Roblox: ACTIVO (ControlMode = 1)", zh: "Roblox 配置文件中: 已启用 (ControlMode = 1)", ja: "Roblox 設定ファイル内: 有効 (ControlMode = 1)" },
    TranslationRow { pt: "No arquivo do Roblox: DESATIVADO (0) — salve no Roblox", en: "In Roblox config file: DISABLED (0) — click Save to Roblox", es: "En el archivo de Roblox: DESACTIVADO (0) — guarda en Roblox", zh: "Roblox 配置文件中: 已关闭 (0) — 请保存到 Roblox", ja: "Roblox 設定ファイル内: 無効 (0) — Roblox に保存してください" },
    TranslationRow { pt: "Define ControlMode = 1 em GlobalBasicSettings_13.xml", en: "Sets ControlMode = 1 in GlobalBasicSettings_13.xml", es: "Define ControlMode = 1 en GlobalBasicSettings_13.xml", zh: "在 GlobalBasicSettings_13.xml 中设置 ControlMode = 1", ja: "GlobalBasicSettings_13.xml に ControlMode = 1 を設定" },
    TranslationRow { pt: "Sempre inicia o menu do Roblox em modo escuro (appStorage.json)", en: "Always starts the Roblox menu in dark mode (appStorage.json)", es: "Inicia siempre el menú de Roblox en modo oscuro (appStorage.json)", zh: "始终以深色模式启动 Roblox 菜单 (appStorage.json)", ja: "常にダークモードで Roblox メニューを起動 (appStorage.json)" },
    TranslationRow { pt: "Reduz uso de VRAM em múltiplas instâncias", en: "Reduces VRAM usage across multiple instances", es: "Reduce el uso de VRAM en múltiples instancias", zh: "降低多开时的显存 (VRAM) 占用", ja: "マルチ起動時の VRAM 使用量を削減" },
    TranslationRow { pt: "Remove bloom/blur pesados (FFlagDisablePostFx)", en: "Removes heavy bloom/blur effects (FFlagDisablePostFx)", es: "Elimina bloom/blur pesados (FFlagDisablePostFx)", zh: "移除高负载泛光/模糊特效 (FFlagDisablePostFx)", ja: "重いブルーム/ブラーを無効化 (FFlagDisablePostFx)" },
    TranslationRow { pt: "Remove bloom, blur e filtros pesados", en: "Removes bloom, blur, and heavy post filters", es: "Elimina bloom, blur y filtros pesados", zh: "移除泛光、模糊和重度滤镜", ja: "ブルーム・ブラー等の重いフィルタを無効化" },
    TranslationRow { pt: "Menos tráfego e CPU ociosa por instância", en: "Less network traffic and idle CPU per instance", es: "Menos tráfico y CPU inactiva por instancia", zh: "减少每个实例的网络流量与后台 CPU 占用", ja: "インスタンス毎の通信量と待機 CPU を削減" },
    TranslationRow { pt: "ATIVADO: 24 FPS, Vulkan, Gráf. 1, 480x320, mudo e mínimo CPU/GPU", en: "ENABLED: 24 FPS, Vulkan, Gfx 1, 480x320, muted, min CPU/GPU", es: "ACTIVADO: 24 FPS, Vulkan, Gráf. 1, 480x320, silencio y mínimo CPU/GPU", zh: "已开启: 24 FPS、Vulkan、画质1、480x320、静音且极低占用", ja: "有効: 24 FPS・Vulkan・画質1・480x320・ミュート・最小負荷" },
    TranslationRow { pt: "DESATIVADO: usa as configurações manuais escolhidas neste perfil", en: "DISABLED: uses the manual settings chosen in this profile", es: "DESACTIVADO: usa los ajustes manuales elegidos en este perfil", zh: "已关闭: 使用此配置中手动选择的设置", ja: "無効: このプロファイルの手動設定を使用します" },
    TranslationRow { pt: "ATIVADA: mostra FPS, GPU, CPU e RAM nas contas com este perfil", en: "ENABLED: shows FPS, GPU, CPU & RAM on accounts using this profile", es: "ACTIVADA: muestra FPS, GPU, CPU y RAM en cuentas con este perfil", zh: "已开启: 在使用此配置的账号上显示 FPS、GPU、CPU 和内存", ja: "有効: このプロファイルのアカウントに FPS・GPU・CPU・RAM を表示" },
    TranslationRow { pt: "DESATIVADA: oculta o HUD de desempenho nas contas com este perfil", en: "DISABLED: hides the performance HUD on accounts using this profile", es: "DESACTIVADA: oculta el HUD de rendimiento en cuentas con este perfil", zh: "已关闭: 在使用此配置的账号上隐藏性能悬浮窗", ja: "無効: このプロファイルのアカウントでは HUD を非表示" },
    TranslationRow { pt: "ATIVADO: envia pulsos automáticos para não cair por inatividade", en: "ENABLED: sends automatic pulses to prevent idle disconnect", es: "ACTIVADO: envía pulsos automáticos para evitar desconexión por inactividad", zh: "已开启: 自动发送防挂机脉冲以防超时掉线", ja: "有効: 放置切断を防ぐパルスを自動送信" },
    TranslationRow { pt: "DESATIVADO: desliga o Anti-AFK nas contas com este perfil", en: "DISABLED: turns off Anti-AFK on accounts using this profile", es: "DESACTIVADO: desactiva el Anti-AFK en cuentas con este perfil", zh: "已关闭: 对使用此配置的账号关闭防挂机", ja: "無効: このプロファイルのアカウントで AFK 防止をオフ" },
    TranslationRow { pt: "ATIVADO: inicia o menu do Roblox sempre em tema escuro", en: "ENABLED: always launches the Roblox menu in dark theme", es: "ACTIVADO: inicia el menú de Roblox siempre en tema oscuro", zh: "已开启: 始终以深色主题启动 Roblox 菜单", ja: "有効: 常にダークテーマで Roblox メニューを起動" },
    TranslationRow { pt: "DESATIVADO: mantém o tema padrão do menu do Roblox", en: "DISABLED: keeps the default Roblox menu theme", es: "DESACTIVADO: mantiene el tema predeterminado de Roblox", zh: "已关闭: 保留 Roblox 默认菜单主题", ja: "無効: Roblox 標準テーマを維持" },
    TranslationRow { pt: "ATIVADO: inicia o Roblox em tela cheia (resolução volta p/ Global)", en: "ENABLED: launches Roblox fullscreen (resets resolution to Global)", es: "ACTIVADO: inicia Roblox en pantalla completa (resolución vuelve a Global)", zh: "已开启: 全屏启动 Roblox（分辨率恢复全局）", ja: "有効: フルスクリーン起動（解像度は共通に戻ります）" },
    TranslationRow { pt: "DESATIVADO: inicia em modo janela usando a resolução escolhida", en: "DISABLED: launches windowed using the selected resolution", es: "DESACTIVADO: inicia en modo ventana con la resolución elegida", zh: "已关闭: 以所选分辨率的窗口模式启动", ja: "無効: 選択した解像度のウィンドウモードで起動" },
    TranslationRow { pt: "ATIVADO: libera a trava de câmera com Shift (ControlMode = 1)", en: "ENABLED: unlocks Shift camera lock (ControlMode = 1)", es: "ACTIVADO: habilita bloqueo de cámara con Shift (ControlMode = 1)", zh: "已开启: 允许使用 Shift 锁定镜头 (ControlMode = 1)", ja: "有効: Shift ロックを有効化 (ControlMode = 1)" },
    TranslationRow { pt: "DESATIVADO: mantém o Shift Lock desligado no Roblox", en: "DISABLED: keeps Shift Lock turned off in Roblox", es: "DESACTIVADO: mantiene Shift Lock desactivado en Roblox", zh: "已关闭: 在 Roblox 中保持关闭 Shift 锁定", ja: "無効: Shift ロックをオフのままにします" },
    TranslationRow { pt: "ATIVADO: exibe a barra nativa de rede/CPU/GPU do próprio Roblox", en: "ENABLED: shows Roblox's native network/CPU/GPU stats bar", es: "ACTIVADO: muestra la barra nativa de red/CPU/GPU de Roblox", zh: "已开启: 显示 Roblox 原生网络/CPU/GPU 统计栏", ja: "有効: Roblox 標準の統計バーを表示" },
    TranslationRow { pt: "DESATIVADO: oculta as estatísticas nativas no topo da tela", en: "DISABLED: hides native stats at the top of the screen", es: "DESACTIVADO: oculta las estadísticas nativas arriba", zh: "已关闭: 隐藏屏幕顶部的原生统计栏", ja: "無効: 画面上部の標準統計を非表示" },
    TranslationRow { pt: "ATIVADO: reduz prioridade e consumo de CPU em segundo plano", en: "ENABLED: lowers background CPU priority and usage", es: "ACTIVADO: reduce prioridad y consumo de CPU en segundo plano", zh: "已开启: 降低后台 CPU 优先级和占用", ja: "有効: バックグラウンド CPU 優先度と消費を削減" },
    TranslationRow { pt: "DESATIVADO: mantém uso normal de CPU para desempenho padrão", en: "DISABLED: keeps normal CPU usage for standard performance", es: "DESACTIVADO: mantiene uso normal de CPU para rendimiento estándar", zh: "已关闭: 保持正常 CPU 优先级以获得标准性能", ja: "無効: 標準パフォーマンスのため通常 CPU を維持" },
    TranslationRow { pt: "ATIVADO: Voxel, sem AA, sem grama e sem DPI alto", en: "ENABLED: Voxel lighting, no AA, no grass, no high DPI", es: "ACTIVADO: Voxel, sin AA, sin césped y sin DPI alto", zh: "已开启: 体素光照、关闭抗锯齿、关闭草地和高清 DPI", ja: "有効: ボクセル・AA無効・草無効・高DPI無効" },
    TranslationRow { pt: "DESATIVADO: renderização gráfica normal da placa de vídeo", en: "DISABLED: normal graphics rendering on your GPU", es: "DESACTIVADO: renderizado gráfico normal de tu GPU", zh: "已关闭: 使用显卡正常图形渲染", ja: "無効: 通常の GPU レンダリング" },
    TranslationRow { pt: "ATIVADO: desliga sombras dinâmicas (FIntRenderShadowIntensity = 0)", en: "ENABLED: turns off dynamic shadows (FIntRenderShadowIntensity = 0)", es: "ACTIVADO: desactiva sombras dinámicas (FIntRenderShadowIntensity = 0)", zh: "已开启: 关闭动态阴影 (FIntRenderShadowIntensity = 0)", ja: "有効: 動的シャドウを無効化 (FIntRenderShadowIntensity = 0)" },
    TranslationRow { pt: "DESATIVADO: mantém as sombras padrão do jogo", en: "DISABLED: keeps default in-game shadows", es: "DESACTIVADO: mantiene las sombras predeterminadas del juego", zh: "已关闭: 保留游戏默认阴影", ja: "無効: ゲーム標準の影を維持" },
    TranslationRow { pt: "ATIVADO: reduz qualidade das texturas e economiza VRAM/GPU", en: "ENABLED: lowers texture quality to save VRAM/GPU", es: "ACTIVADO: reduce calidad de texturas y ahorra VRAM/GPU", zh: "已开启: 降低纹理画质以节省显存/GPU", ja: "有効: テクスチャ品質を下げ VRAM/GPU を節約" },
    TranslationRow { pt: "DESATIVADO: mantém as texturas na resolução normal", en: "DISABLED: keeps textures at normal resolution", es: "DESACTIVADO: mantiene las texturas en resolución normal", zh: "已关闭: 保持正常纹理分辨率", ja: "無効: 通常解像度のテクスチャを維持" },
    TranslationRow { pt: "ATIVADO: remove bloom, blur e filtros pesados", en: "ENABLED: removes bloom, blur, and heavy post filters", es: "ACTIVADO: elimina bloom, blur y filtros pesados", zh: "已开启: 移除泛光、模糊和重度后期滤镜", ja: "有効: ブルーム・ブラー等の重い効果を無効化" },
    TranslationRow { pt: "DESATIVADO: mantém os efeitos visuais de pós-processamento", en: "DISABLED: keeps post-processing visual effects", es: "DESACTIVADO: mantiene los efectos visuales de posprocesado", zh: "已关闭: 保留后期处理视觉特效", ja: "無効: ポストプロセス効果を維持" },
    TranslationRow { pt: "ATIVADO: menos tráfego de rede e CPU ociosa por instância", en: "ENABLED: less network traffic and idle CPU per instance", es: "ACTIVADO: menos tráfico de red y CPU inactiva por instancia", zh: "已开启: 减少每个实例的网络流量与后台 CPU", ja: "有効: インスタンス毎の通信量と待機 CPU を削減" },
    TranslationRow { pt: "DESATIVADO: mantém a telemetria padrão do cliente Roblox", en: "DISABLED: keeps default Roblox client telemetry", es: "DESACTIVADO: mantiene la telemetría estándar del cliente Roblox", zh: "已关闭: 保留 Roblox 客户端默认遥测", ja: "無効: Roblox 標準のテレメトリを維持" },
    TranslationRow { pt: "Clique em Editar para personalizar ou aplique um perfil em Contas & Login -> Perfil.", en: "Click Edit to customize or apply a profile in Accounts & Login -> Profile.", es: "Haz clic en Editar para personalizar o aplica un perfil en Cuentas y Login -> Perfil.", zh: "点击“编辑”自定义，或在“账号与登录 -> 配置”中应用。", ja: "「編集」でカスタマイズ、または「アカウント -> プロフ」から適用します。" },
    TranslationRow { pt: "Jogo Direto", en: "Direct Join", es: "Juego Directo", zh: "直连游戏", ja: "ゲーム直行" },
    TranslationRow { pt: "Ex.: Farm Leve, PvP 144 FPS, Eco Noturno...", en: "e.g. Light Farm, PvP 144 FPS, Night Eco...", es: "Ej.: Farm Ligero, PvP 144 FPS, Eco Nocturno...", zh: "例如: 轻量挂机、PvP 144 FPS、夜间省电...", ja: "例: 軽量ファーム、PvP 144 FPS、夜間エコ..." },
    TranslationRow { pt: "Nome do Perfil (Ex.: Farm Leve, PvP 144 FPS, Eco...)", en: "Profile Name (e.g. Light Farm, PvP 144 FPS, Eco...)", es: "Nombre del Perfil (Ej.: Farm Ligero, PvP 144 FPS...)", zh: "配置名称 (例如: 轻量挂机、PvP 144 FPS...)", ja: "プロファイル名 (例: 軽量ファーム、PvP 144 FPS...)" },
    TranslationRow { pt: "ATIVADA: o Roblox ajusta a qualidade automaticamente", en: "ENABLED: Roblox adjusts graphics quality automatically", es: "ACTIVADA: Roblox ajusta la calidad automáticamente", zh: "已开启: Roblox 自动调节画面质量", ja: "有効: Roblox が画質を自動調整します" },
    TranslationRow { pt: "DESATIVADA: usa o nível gráfico manual selecionado abaixo", en: "DISABLED: uses the manual graphics level selected below", es: "DESACTIVADA: usa el nivel gráfico manual seleccionado abajo", zh: "已关闭: 使用下方选择的手动画面等级", ja: "無効: 下で選択した手動グラフィックレベルを使用" },

    // Anti-AFK tab (complete coverage)
    TranslationRow { pt: "Envia pulsos periódicos automaticamente antes do limite de 20 min do Roblox.", en: "Automatically sends periodic pulses before Roblox's 20-minute idle kick.", es: "Envía pulsos periódicos automáticamente antes del límite de 20 min de Roblox.", zh: "在 Roblox 20 分钟超时踢出前自动发送周期性防挂机脉冲。", ja: "Roblox の 20 分放置切断前に自動で定期パルスを送信します。" },
    TranslationRow { pt: "Anti-AFK Pausado", en: "Anti-AFK Paused", es: "Anti-AFK Pausado", zh: "防挂机已暂停", ja: "AFK 防止一時停止" },
    TranslationRow { pt: "Aguardando janela do Roblox...", en: "Waiting for a Roblox window...", es: "Esperando ventana de Roblox...", zh: "等待 Roblox 窗口...", ja: "Roblox ウィンドウを待機中..." },
    TranslationRow { pt: "Nenhuma janela com AFK ON (clique em 'Todas ON')", en: "No window has AFK ON (click 'All ON')", es: "Ninguna ventana con AFK ON (haz clic en 'Todas ON')", zh: "没有启用防挂机的窗口（点击“全部开启”）", ja: "AFK ON のウィンドウがありません（「すべて ON」をクリック）" },
    TranslationRow { pt: "Pausar Anti-AFK", en: "Pause Anti-AFK", es: "Pausar Anti-AFK", zh: "暂停防挂机", ja: "AFK 防止を一時停止" },
    TranslationRow { pt: "Ativar Anti-AFK", en: "Enable Anti-AFK", es: "Activar Anti-AFK", zh: "开启防挂机", ja: "AFK 防止を有効化" },
    TranslationRow { pt: "Testar Pulso (F8)", en: "Test Pulse (F8)", es: "Probar Pulso (F8)", zh: "测试脉冲 (F8)", ja: "パルス確認 (F8)" },
    TranslationRow { pt: "Intervalo aleatório (Min–Max)", en: "Random interval (Min–Max)", es: "Intervalo aleatorio (Mín–Máx)", zh: "随机间隔 (最小–最大)", ja: "ランダム間隔 (最小〜最大)" },
    TranslationRow { pt: "Sorteia o tempo abaixo do limite de 20 min do Roblox", en: "Picks a random time safely below Roblox's 20-min limit", es: "Sortea el tiempo por debajo del límite de 20 min de Roblox", zh: "在 Roblox 20 分钟安全范围内随机抽取时间", ja: "Roblox の 20 分制限未満でランダムに時間を決定" },
    TranslationRow { pt: "Intervalo mínimo (1–18 min)", en: "Minimum interval (1–18 min)", es: "Intervalo mínimo (1–18 min)", zh: "最小间隔 (1–18 分钟)", ja: "最小間隔 (1〜18 分)" },
    TranslationRow { pt: "Intervalo máximo (limite seguro Roblox)", en: "Maximum interval (safe Roblox limit)", es: "Intervalo máximo (límite seguro Roblox)", zh: "最大间隔 (Roblox 安全上限)", ja: "最大間隔 (Roblox 安全上限)" },
    TranslationRow { pt: "Intervalo fixo entre pulsos (1–18 min)", en: "Fixed interval between pulses (1–18 min)", es: "Intervalo fijo entre pulsos (1–18 min)", zh: "固定脉冲间隔 (1–18 分钟)", ja: "固定パルス間隔 (1〜18 分)" },
    TranslationRow { pt: "Tempo independente por janela", en: "Independent timer per window", es: "Tiempo independiente por ventana", zh: "每个窗口独立计时", ja: "ウィンドウ毎に独立タイマー" },
    TranslationRow { pt: "Cada conta pula no seu próprio tempo (não sincronizado)", en: "Each account pulses on its own schedule (unsynchronized)", es: "Cada cuenta salta a su propio tiempo (no sincronizado)", zh: "每个账号按各自节奏防挂机（不同步）", ja: "各アカウントが独自のタイミングで動作（非同期）" },
    TranslationRow { pt: "Simulação humanizada (anti-robótico)", en: "Humanized input (anti-robotic)", es: "Simulación humanizada (anti-robótico)", zh: "拟人化输入（防机械检测）", ja: "人間らしい入力（機械的動作回避）" },
    TranslationRow { pt: "Varia duração da tecla, pausas, ordem e micro-movimentos", en: "Varies key hold duration, pauses, order, and micro-movements", es: "Varía duración de tecla, pausas, orden y micro-movimientos", zh: "随机变化按键时长、停顿、顺序和微操作", ja: "キー長押し時間・間隔・順序・微小移動をランダム化" },
    TranslationRow { pt: "Variar ação aleatoriamente", en: "Randomize action", es: "Variar acción aleatoriamente", zh: "随机切换动作", ja: "アクションをランダム切替" },
    TranslationRow { pt: "Alterna entre Pulo, W/S e Câmera a cada ciclo", en: "Alternates between Jump, W/S, and Camera each cycle", es: "Alterna entre Salto, W/S y Cámara en cada ciclo", zh: "每个周期在跳跃、W/S 移动和镜头间切换", ja: "周期毎にジャンプ・W/S・カメラ回転を切替" },
    TranslationRow { pt: "Detectar janelas automaticamente", en: "Auto-detect Roblox windows", es: "Detectar ventanas automáticamente", zh: "自动检测游戏窗口", ja: "ウィンドウを自動検出" },
    TranslationRow { pt: "Reconhece todas as janelas do Roblox abertas", en: "Finds all open Roblox windows automatically", es: "Reconoce todas las ventanas de Roblox abiertas", zh: "自动识别所有已打开的 Roblox 窗口", ja: "開いているすべての Roblox ウィンドウを自動認識" },
    TranslationRow { pt: "Não interromper se estiver jogando", en: "Don't interrupt active play", es: "No interrumpir si estás jugando", zh: "正在游玩时不打断", ja: "プレイ中は割り込まない" },
    TranslationRow { pt: "Só pula no Roblox em foco se ficar ocioso (>10s)", en: "Only pulses the focused Roblox window if idle (>10s)", es: "Solo salta en el Roblox activo si está inactivo (>10s)", zh: "仅在当前聚焦窗口空闲超 10 秒后才触发", ja: "フォーカス中のウィンドウは 10 秒以上無操作時のみ実行" },
    TranslationRow { pt: "Sortear", en: "Roll", es: "Sortear", zh: "随机", ja: "抽選" },
    TranslationRow { pt: "Detectar", en: "Scan", es: "Detectar", zh: "扫描", ja: "検出" },
    TranslationRow { pt: "Nenhuma janela do Roblox aberta no momento.", en: "No Roblox windows currently open.", es: "No hay ventanas de Roblox abiertas ahora.", zh: "当前没有打开的 Roblox 窗口。", ja: "現在開いている Roblox ウィンドウはありません。" },
    TranslationRow { pt: "Quando abrir o jogo, cada janela aparecerá aqui com seu tempo individual.", en: "Once you launch a game, each window appears here with its own timer.", es: "Al abrir el juego, cada ventana aparecerá aquí con su tiempo individual.", zh: "打开游戏后，每个窗口将在此显示独立倒计时。", ja: "ゲーム起動後、各ウィンドウが個別タイマー付きで表示されます。" },
    TranslationRow { pt: "Registro de Atividades", en: "Activity Log", es: "Registro de Actividades", zh: "活动日志", ja: "アクティビティログ" },

    // Performance Dashboard & Overlay Editor (complete coverage)
    TranslationRow { pt: "Modo Admin (FPS/°C)", en: "Admin Mode (FPS/°C)", es: "Modo Admin (FPS/°C)", zh: "管理员模式 (FPS/°C)", ja: "管理者モード (FPS/°C)" },
    TranslationRow { pt: "Mostra o painel flutuante mesmo sem marcar a conta", en: "Shows the floating HUD even without toggling each account", es: "Muestra el panel flotante incluso sin marcar cada cuenta", zh: "即使未勾选单个账号也在所有窗口显示悬浮窗", ja: "アカウント個別設定なしでもフローティング HUD を表示" },
    TranslationRow { pt: "ESCOLHA OS SENSORES ATIVOS:", en: "CHOOSE ACTIVE SENSORS:", es: "ELIGE LOS SENSORES ACTIVOS:", zh: "选择启用的传感器:", ja: "有効にするセンサーを選択:" },
    TranslationRow { pt: "Offline — clique em HUD ON para monitorar ao abrir", en: "Offline — click HUD ON to monitor when launched", es: "Offline — haz clic en HUD ON para monitorear al abrir", zh: "离线 — 点击 HUD ON 可在启动时自动监控", ja: "オフライン — HUD ON で起動時に自動監視" },
    TranslationRow { pt: "HUD será aberto automaticamente ao iniciar esta conta", en: "HUD will open automatically when this account launches", es: "El HUD se abrirá automáticamente al iniciar esta cuenta", zh: "启动此账号时将自动打开性能悬浮窗", ja: "このアカウント起動時に HUD を自動で開きます" },
    TranslationRow { pt: "100% seguro (sem injeção no Roblox): painel flutuante externo que não rouba cliques.", en: "100% safe (no Roblox injection): external click-through floating overlay.", es: "100% seguro (sin inyección en Roblox): panel flotante externo que no roba clics.", zh: "100% 安全（无游戏注入）：外部透明悬浮窗，不抢夺鼠标点击。", ja: "100% 安全（インジェクション無し）：クリック透過の外部フローティング HUD。" },
    TranslationRow { pt: "Use 'Ativar Admin' p/ FPS real", en: "Use 'Admin Mode' for real FPS", es: "Usa 'Modo Admin' para FPS real", zh: "使用“管理员模式”获取实时帧率", ja: "実測 FPS には「管理者モード」を使用" },
    TranslationRow { pt: "Abra uma janela do Roblox", en: "Launch a Roblox window", es: "Abre una ventana de Roblox", zh: "请打开一个 Roblox 窗口", ja: "Roblox ウィンドウを開いてください" },
    TranslationRow { pt: "Aguardando", en: "Waiting", es: "Esperando", zh: "等待中", ja: "待機中" },
    TranslationRow { pt: "Janela aberta • Lendo métricas...", en: "Window open • Reading metrics...", es: "Ventana abierta • Leyendo métricas...", zh: "窗口已打开 • 读取指标中...", ja: "ウィンドウ起動中 • 指標読取中..." },
    TranslationRow { pt: "PERFIL:", en: "PROFILE:", es: "PERFIL:", zh: "配置:", ja: "プロフ:" },
    TranslationRow { pt: "PADRÕES:", en: "PRESETS:", es: "ESTÁNDAR:", zh: "默认预设:", ja: "標準:" },
    TranslationRow { pt: "Clássico", en: "Classic", es: "Clásico", zh: "经典", ja: "クラシック" },
    TranslationRow { pt: "Só FPS", en: "FPS Only", es: "Solo FPS", zh: "仅帧率", ja: "FPSのみ" },
    TranslationRow { pt: "Discreto", en: "Minimal", es: "Discreto", zh: "极简", ja: "ミニマル" },
    TranslationRow { pt: "Completo", en: "Full", es: "Completo", zh: "完整", ja: "フル" },
    TranslationRow { pt: "Barra Topo", en: "Top Bar", es: "Barra Sup.", zh: "顶部栏", ja: "上部バー" },
    TranslationRow { pt: "Salvo", en: "Saved", es: "Guardado", zh: "已保存", ja: "保存済" },
    TranslationRow { pt: "Salvar ●", en: "Save ●", es: "Guardar ●", zh: "保存 ●", ja: "保存 ●" },
    TranslationRow { pt: "Clonar", en: "Clone", es: "Clonar", zh: "克隆", ja: "複製" },
    TranslationRow { pt: "+ Novo", en: "+ New", es: "+ Nuevo", zh: "+ 新建", ja: "+ 新規" },
    TranslationRow { pt: "Resetar", en: "Reset", es: "Restaurar", zh: "重置", ja: "リセット" },
    TranslationRow { pt: "Escala", en: "Scale", es: "Escala", zh: "缩放", ja: "拡大率" },
    TranslationRow { pt: "Opacidade", en: "Opacity", es: "Opacidad", zh: "不透明度", ja: "不透明度" },
    TranslationRow { pt: "Mover: Item", en: "Move: Item", es: "Mover: Item", zh: "移动: 单项", ja: "移動: 個別" },
    TranslationRow { pt: "Mover: Tudo", en: "Move: All", es: "Mover: Todo", zh: "移动: 全部", ja: "移動: 全体" },
    TranslationRow { pt: "ALINHAMENTO", en: "ALIGNMENT", es: "ALINEACIÓN", zh: "对齐位置", ja: "配置位置" },
    TranslationRow { pt: "T. Esq", en: "Top L", es: "Sup. I", zh: "左上", ja: "左上" },
    TranslationRow { pt: "Topo", en: "Top", es: "Arriba", zh: "顶部", ja: "上中央" },
    TranslationRow { pt: "T. Dir", en: "Top R", es: "Sup. D", zh: "右上", ja: "右上" },
    TranslationRow { pt: "Esq.", en: "Left", es: "Izq.", zh: "左侧", ja: "左" },
    TranslationRow { pt: "Centro", en: "Center", es: "Centro", zh: "居中", ja: "中央" },
    TranslationRow { pt: "Dir.", en: "Right", es: "Der.", zh: "右侧", ja: "右" },
    TranslationRow { pt: "I. Esq", en: "Bot L", es: "Inf. I", zh: "左下", ja: "左下" },
    TranslationRow { pt: "Base", en: "Bottom", es: "Abajo", zh: "底部", ja: "下中央" },
    TranslationRow { pt: "I. Dir", en: "Bot R", es: "Inf. D", zh: "右下", ja: "右下" },
    TranslationRow { pt: "ADICIONAR", en: "ADD ELEMENT", es: "AÑADIR", zh: "添加元素", ja: "要素を追加" },
    TranslationRow { pt: "+ Valor", en: "+ Value", es: "+ Valor", zh: "+ 数值", ja: "+ 数値" },
    TranslationRow { pt: "+ Barra", en: "+ Bar", es: "+ Barra", zh: "+ 进度条", ja: "+ バー" },
    TranslationRow { pt: "+ Gráfico", en: "+ Graph", es: "+ Gráfico", zh: "+ 图表", ja: "+ グラフ" },
    TranslationRow { pt: "+ Caixa", en: "+ Box", es: "+ Caja", zh: "+ 背景框", ja: "+ ボックス" },
    TranslationRow { pt: "+ Texto", en: "+ Text", es: "+ Texto", zh: "+ 文本", ja: "+ テキスト" },
    TranslationRow { pt: "+ Relógio", en: "+ Clock", es: "+ Reloj", zh: "+ 时钟", ja: "+ 時計" },
    TranslationRow { pt: "+ Nome da Conta / Janela", en: "+ Account / Window Name", es: "+ Nombre Cuenta / Ventana", zh: "+ 账号 / 窗口名称", ja: "+ アカウント / ウィンドウ名" },
    TranslationRow { pt: "PRÉ-VISUALIZAÇÃO 16:9 (ARRASTE • CANTOS P/ TAMANHO • BOTÃO DIREITO APAGA)", en: "16:9 LIVE PREVIEW (DRAG • CORNERS TO RESIZE • RIGHT-CLICK TO DELETE)", es: "VISTA PREVIA 16:9 (ARRASTRA • ESQUINAS TAMAÑO • CLIC DERECHO BORRA)", zh: "16:9 实时预览（拖拽移动 • 边角缩放 • 右键删除）", ja: "16:9 プレビュー（ドラッグ移動 • 角でサイズ変更 • 右クリック削除）" },
    TranslationRow { pt: "PROPRIEDADES DO ELEMENTO", en: "ELEMENT PROPERTIES", es: "PROPIEDADES DEL ELEMENTO", zh: "元素属性", ja: "要素のプロパティ" },
    TranslationRow { pt: "Visível", en: "Visible", es: "Visible", zh: "可见", ja: "表示" },
    TranslationRow { pt: "Sensor (clique p/ lista completa):", en: "Sensor (click for full list):", es: "Sensor (clic para lista completa):", zh: "传感器（点击查看完整列表）:", ja: "センサー（クリックで全一覧）:" },
    TranslationRow { pt: "Texto:", en: "Text:", es: "Texto:", zh: "文本:", ja: "テキスト:" },
    TranslationRow { pt: "Rótulo:", en: "Label:", es: "Etiqueta:", zh: "标签:", ja: "ラベル:" },
    TranslationRow { pt: "Rótulo", en: "Label", es: "Etiqueta", zh: "标签", ja: "ラベル" },
    TranslationRow { pt: "Unidade:", en: "Unit:", es: "Unidad:", zh: "单位:", ja: "単位:" },
    TranslationRow { pt: "Unid.", en: "Unit", es: "Unid.", zh: "单位", ja: "単位" },
    TranslationRow { pt: "Tamanho da letra", en: "Font size", es: "Tamaño de fuente", zh: "字体大小", ja: "文字サイズ" },
    TranslationRow { pt: "Negrito", en: "Bold", es: "Negrita", zh: "粗体", ja: "太字" },
    TranslationRow { pt: "Cor principal:", en: "Primary color:", es: "Color principal:", zh: "主颜色:", ja: "メインカラー:" },
    TranslationRow { pt: "Cor de fundo:", en: "Background color:", es: "Color de fondo:", zh: "背景颜色:", ja: "背景色:" },
    TranslationRow { pt: "Mostrar borda", en: "Show border", es: "Mostrar borde", zh: "显示边框", ja: "枠線を表示" },
    TranslationRow { pt: "Largura", en: "Width", es: "Ancho", zh: "宽度", ja: "幅" },
    TranslationRow { pt: "Altura", en: "Height", es: "Alto", zh: "高度", ja: "高さ" },
    TranslationRow { pt: "Espessura", en: "Thickness", es: "Grosor", zh: "粗细", ja: "太さ" },
    TranslationRow { pt: "Alterações salvas automaticamente no perfil ativo e aplicadas ao vivo.", en: "Changes are saved automatically to the active profile and applied live.", es: "Los cambios se guardan automáticamente en el perfil activo y se aplican en vivo.", zh: "更改会自动保存到当前配置并实时应用。", ja: "変更はアクティブなプロファイルに自動保存され即座に反映されます。" },
    TranslationRow { pt: "Mostrar em Todas", en: "Show on All", es: "Mostrar en Todas", zh: "在全部窗口显示", ja: "すべてに表示" },
    TranslationRow { pt: "HUD Global: ON", en: "Global HUD: ON", es: "HUD Global: ON", zh: "全局 HUD: 开", ja: "共通 HUD: ON" },
    TranslationRow { pt: "Nenhum elemento selecionado", en: "No element selected", es: "Ningún elemento seleccionado", zh: "未选择任何元素", ja: "要素が選択されていません" },
    TranslationRow { pt: "Clique num elemento na pré-visualização", en: "Click an element in the preview", es: "Haz clic en un elemento de la vista previa", zh: "点击预览中的元素", ja: "プレビュー内の要素をクリック" },
    TranslationRow { pt: "ou na lista de Camadas à esquerda", en: "or in the Layers list on the left", es: "o en la lista de Capas a la izquierda", zh: "或在左侧图层列表中选择", ja: "または左側のレイヤー一覧から選択" },
    TranslationRow { pt: "para editar cor, fonte, sensor e posição.", en: "to edit color, font, sensor, and position.", es: "para editar color, fuente, sensor y posición.", zh: "以编辑颜色、字体、传感器和位置。", ja: "して色・フォント・センサー・位置を編集。" },
    TranslationRow { pt: "Nome do perfil...", en: "Profile name...", es: "Nombre del perfil...", zh: "配置名称...", ja: "プロファイル名..." },

    // Overlay Sensors (all 31 HyperCore sensors)
    TranslationRow { pt: "FPS (Jogo)", en: "FPS (Game)", es: "FPS (Juego)", zh: "帧率 (游戏)", ja: "FPS (ゲーム)" },
    TranslationRow { pt: "Uso GPU (%)", en: "GPU Usage (%)", es: "Uso GPU (%)", zh: "GPU 使用率 (%)", ja: "GPU 使用率 (%)" },
    TranslationRow { pt: "Temp GPU (°C)", en: "GPU Temp (°C)", es: "Temp GPU (°C)", zh: "GPU 温度 (°C)", ja: "GPU 温度 (°C)" },
    TranslationRow { pt: "Hotspot GPU (°C)", en: "GPU Hotspot (°C)", es: "Hotspot GPU (°C)", zh: "GPU 热点温度 (°C)", ja: "GPU ホットスポット (°C)" },
    TranslationRow { pt: "Clock Núcleo GPU (MHz)", en: "GPU Core Clock (MHz)", es: "Reloj Núcleo GPU (MHz)", zh: "GPU 核心频率 (MHz)", ja: "GPU コアクロック (MHz)" },
    TranslationRow { pt: "Clock Memória GPU (MHz)", en: "GPU Memory Clock (MHz)", es: "Reloj Memoria GPU (MHz)", zh: "GPU 显存频率 (MHz)", ja: "GPU メモリクロック (MHz)" },
    TranslationRow { pt: "Consumo GPU (W)", en: "GPU Power (W)", es: "Consumo GPU (W)", zh: "GPU 功耗 (W)", ja: "GPU 消費電力 (W)" },
    TranslationRow { pt: "Tensão GPU (V)", en: "GPU Voltage (V)", es: "Voltaje GPU (V)", zh: "GPU 电压 (V)", ja: "GPU 電圧 (V)" },
    TranslationRow { pt: "Ventoinha GPU (%)", en: "GPU Fan (%)", es: "Ventilador GPU (%)", zh: "GPU 风扇 (%)", ja: "GPU ファン (%)" },
    TranslationRow { pt: "Ventoinha GPU (RPM)", en: "GPU Fan (RPM)", es: "Ventilador GPU (RPM)", zh: "GPU 风扇 (RPM)", ja: "GPU ファン (RPM)" },
    TranslationRow { pt: "VRAM Usada (GB)", en: "VRAM Used (GB)", es: "VRAM Usada (GB)", zh: "已用显存 (GB)", ja: "使用 VRAM (GB)" },
    TranslationRow { pt: "Uso VRAM (%)", en: "VRAM Usage (%)", es: "Uso VRAM (%)", zh: "显存使用率 (%)", ja: "VRAM 使用率 (%)" },
    TranslationRow { pt: "Temp VRAM (°C)", en: "VRAM Temp (°C)", es: "Temp VRAM (°C)", zh: "显存温度 (°C)", ja: "VRAM 温度 (°C)" },
    TranslationRow { pt: "Uso Total CPU (%)", en: "Total CPU Usage (%)", es: "Uso Total CPU (%)", zh: "CPU 总使用率 (%)", ja: "CPU 合計使用率 (%)" },
    TranslationRow { pt: "Núcleo CPU +Ocupado (%)", en: "Max CPU Core (%)", es: "Núcleo CPU Máx. (%)", zh: "最高 CPU 核心 (%)", ja: "最大 CPU コア (%)" },
    TranslationRow { pt: "Temp CPU (°C)", en: "CPU Temp (°C)", es: "Temp CPU (°C)", zh: "CPU 温度 (°C)", ja: "CPU 温度 (°C)" },
    TranslationRow { pt: "Clock Médio CPU (MHz)", en: "Avg CPU Clock (MHz)", es: "Reloj Medio CPU (MHz)", zh: "CPU 平均频率 (MHz)", ja: "CPU 平均クロック (MHz)" },
    TranslationRow { pt: "Clock Máximo CPU (MHz)", en: "Max CPU Clock (MHz)", es: "Reloj Máx. CPU (MHz)", zh: "CPU 最大频率 (MHz)", ja: "CPU 最大クロック (MHz)" },
    TranslationRow { pt: "Consumo CPU (W)", en: "CPU Power (W)", es: "Consumo CPU (W)", zh: "CPU 功耗 (W)", ja: "CPU 消費電力 (W)" },
    TranslationRow { pt: "Tensão CPU (V)", en: "CPU Voltage (V)", es: "Voltaje CPU (V)", zh: "CPU 电压 (V)", ja: "CPU 電圧 (V)" },
    TranslationRow { pt: "RAM Sistema (GB)", en: "System RAM (GB)", es: "RAM Sistema (GB)", zh: "系统内存 (GB)", ja: "システム RAM (GB)" },
    TranslationRow { pt: "Uso RAM (%)", en: "RAM Usage (%)", es: "Uso RAM (%)", zh: "内存使用率 (%)", ja: "RAM 使用率 (%)" },
    TranslationRow { pt: "RAM Conta (MB)", en: "Account RAM (MB)", es: "RAM Cuenta (MB)", zh: "账号内存 (MB)", ja: "アカウント RAM (MB)" },
    TranslationRow { pt: "Disco Ocupado (%)", en: "Disk Busy (%)", es: "Disco Ocupado (%)", zh: "磁盘占用 (%)", ja: "ディスク使用率 (%)" },
    TranslationRow { pt: "Temp SSD/Disco (°C)", en: "SSD/Disk Temp (°C)", es: "Temp SSD/Disco (°C)", zh: "固态/磁盘温度 (°C)", ja: "SSD/ディスク温度 (°C)" },
    TranslationRow { pt: "Temp Placa-Mãe (°C)", en: "Motherboard Temp (°C)", es: "Temp Placa Base (°C)", zh: "主板温度 (°C)", ja: "マザーボード温度 (°C)" },
    TranslationRow { pt: "Latência Drivers DPC (%)", en: "DPC Driver Latency (%)", es: "Latencia Drivers DPC (%)", zh: "DPC 驱动延迟 (%)", ja: "DPC ドライバ遅延 (%)" },
    TranslationRow { pt: "Rede Download (MB/s)", en: "Net Download (MB/s)", es: "Red Descarga (MB/s)", zh: "网络下载 (MB/s)", ja: "ネットワーク下り (MB/s)" },
    TranslationRow { pt: "Rede Upload (MB/s)", en: "Net Upload (MB/s)", es: "Red Subida (MB/s)", zh: "网络上行 (MB/s)", ja: "ネットワーク上り (MB/s)" },

    // Enum labels used across tabs
    TranslationRow { pt: "Topo Esq.", en: "Top Left", es: "Sup. Izq.", zh: "左上", ja: "左上" },
    TranslationRow { pt: "Topo Dir.", en: "Top Right", es: "Sup. Der.", zh: "右上", ja: "右上" },
    TranslationRow { pt: "Inf. Esq.", en: "Bot. Left", es: "Inf. Izq.", zh: "左下", ja: "左下" },
    TranslationRow { pt: "Inf. Dir.", en: "Bot. Right", es: "Inf. Der.", zh: "右下", ja: "右下" },
    TranslationRow { pt: "Híbrido (Recomendado)", en: "Hybrid (Recommended)", es: "Híbrido (Recomendado)", zh: "混合模式 (推荐)", ja: "ハイブリッド (推奨)" },
    TranslationRow { pt: "Silencioso (Sem Foco — Experimental)", en: "Silent (No Focus — Experimental)", es: "Silencioso (Sin Foco — Experimental)", zh: "静默模式 (无焦点 — 实验)", ja: "サイレント (非フォーカス・実験)" },
    TranslationRow { pt: "Foco Rápido + Tecla", en: "Quick Focus + Key", es: "Enfoque Rápido + Tecla", zh: "快速聚焦 + 按键", ja: "クイックフォーカス + キー" },
    TranslationRow { pt: "Espaço (Pular)", en: "Space (Jump)", es: "Espacio (Saltar)", zh: "空格 (跳跃)", ja: "スペース (ジャンプ)" },
    TranslationRow { pt: "W / S (Micro-passo)", en: "W / S (Micro-step)", es: "W / S (Micro-paso)", zh: "W / S (微移)", ja: "W / S (微移動)" },
    TranslationRow { pt: "Setas (Girar Câmera)", en: "Arrows (Rotate Camera)", es: "Flechas (Girar Cámara)", zh: "方向键 (旋转镜头)", ja: "矢印キー (カメラ回転)" },
    TranslationRow { pt: "Instalada", en: "Installed", es: "Instalada", zh: "已安装", ja: "導入済" },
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
        let translated_name = tr(lang, rest);
        return Cow::Owned(match lang {
            AppLanguage::En => format!("Profile: {}", translated_name),
            AppLanguage::Es => format!("Perfil: {}", translated_name),
            AppLanguage::Zh => format!("配置: {}", translated_name),
            AppLanguage::Ja => format!("プロファイル: {}", translated_name),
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
        let s = rest.replace("Jogo Direto", pick_lang(lang, "Jogo Direto", "Direct Join", "Juego Directo", "直连游戏", "ゲーム直行"));
        return Cow::Owned(match lang {
            AppLanguage::En => format!("In use ({}", s),
            AppLanguage::Es => format!("En uso ({}", s),
            AppLanguage::Zh => format!("使用中 ({}", s),
            AppLanguage::Ja => format!("使用中 ({}", s),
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

    // ---- Tab 2 (Multi-Instance) dynamic patterns ----
    if let Some(rest) = pt_text.strip_prefix("Status: ") {
        let translated_status = translate_mutex_status(lang, rest);
        return Cow::Owned(match lang {
            AppLanguage::En => format!("Status: {}", translated_status),
            AppLanguage::Es => format!("Estado: {}", translated_status),
            AppLanguage::Zh => format!("状态: {}", translated_status),
            AppLanguage::Ja => format!("ステータス: {}", translated_status),
            _ => pt_text.to_string(),
        });
    }
    if let Some(rest) = pt_text.strip_prefix("Versão: ") {
        return Cow::Owned(match lang {
            AppLanguage::En => format!("Version: {}", rest),
            AppLanguage::Es => format!("Versión: {}", rest),
            AppLanguage::Zh => format!("版本: {}", rest),
            AppLanguage::Ja => format!("バージョン: {}", rest),
            _ => pt_text.to_string(),
        });
    }
    if let Some(rest) = pt_text.strip_prefix("Instâncias Roblox em Execução (") {
        let num = rest.trim_end_matches(')');
        return Cow::Owned(match lang {
            AppLanguage::En => format!("Running Roblox Instances ({})", num),
            AppLanguage::Es => format!("Instancias de Roblox en Ejecución ({})", num),
            AppLanguage::Zh => format!("运行中的 Roblox 实例 ({})", num),
            AppLanguage::Ja => format!("実行中の Roblox インスタンス ({})", num),
            _ => pt_text.to_string(),
        });
    }
    if let Some(rest) = pt_text.strip_prefix("Janela #") {
        return Cow::Owned(match lang {
            AppLanguage::En => format!("Window #{}", rest),
            AppLanguage::Es => format!("Ventana #{}", rest),
            AppLanguage::Zh => format!("窗口 #{}", rest),
            AppLanguage::Ja => format!("ウィンドウ #{}", rest),
            _ => pt_text.to_string(),
        });
    }

    // ---- Tab 3 (FPS Limiter) dynamic patterns ----
    if let Some(rest) = pt_text.strip_prefix("Tempo por quadro: ") {
        let mut s = rest.to_string();
        for (pt_h, en_h, es_h, zh_h, ja_h) in [
            (
                "Ultra economia — ideal para várias contas AFK",
                "Ultra low power — ideal for multiple AFK accounts",
                "Ultra ahorro — ideal para varias cuentas AFK",
                "超低功耗 — 适合多账号挂机",
                "超省電力 — 複数アカウントの AFK に最適",
            ),
            (
                "Baixo consumo — ótimo para múltiplas janelas",
                "Low power — great for multiple windows",
                "Bajo consumo — ideal para múltiples ventanas",
                "低功耗 — 适合多窗口运行",
                "低消費 — 複数ウィンドウに最適",
            ),
            (
                "Equilíbrio clássico — leve na maioria dos PCs",
                "Classic balance — smooth on most PCs",
                "Equilibrio clásico — ligero en la mayoría de PCs",
                "经典平衡 — 适合大多数电脑",
                "標準バランス — 多くの PC で快適",
            ),
            (
                "Alta fluidez — ideal para monitores 120/144 Hz",
                "High fluidity — great for 120/144 Hz displays",
                "Alta fluidez — ideal para monitores 120/144 Hz",
                "高流畅度 — 适合 120/144 Hz 显示器",
                "高滑らかさ — 120/144 Hz モニターに最適",
            ),
            (
                "Competitivo — máxima taxa de quadros",
                "Competitive — maximum framerate",
                "Competitivo — máxima tasa de cuadros",
                "竞技模式 — 最高帧率",
                "競技向け — 最大フレームレート",
            ),
        ] {
            if s.contains(pt_h) {
                s = s.replace(pt_h, pick_lang(lang, pt_h, en_h, es_h, zh_h, ja_h));
            }
        }
        return Cow::Owned(match lang {
            AppLanguage::En => format!("Frame time: {}", s),
            AppLanguage::Es => format!("Tiempo por cuadro: {}", s),
            AppLanguage::Zh => format!("帧耗时: {}", s),
            AppLanguage::Ja => format!("フレーム時間: {}", s),
            _ => pt_text.to_string(),
        });
    }
    if let Some(rest) = pt_text.strip_prefix("Simulação (") {
        let s = rest
            .replace("x a ", pick_lang(lang, "x a ", "x @ ", "x a ", "x @ ", "x @ "))
            .replace("Ilimitado", pick_lang(lang, "Ilimitado", "Unlimited", "Ilimitado", "无限制", "無制限"));
        return Cow::Owned(match lang {
            AppLanguage::En => format!("Simulation ({}", s),
            AppLanguage::Es => format!("Simulación ({}", s),
            AppLanguage::Zh => format!("负载模拟 ({}", s),
            AppLanguage::Ja => format!("シミュレーション ({}", s),
            _ => pt_text.to_string(),
        });
    }
    if let Some(num) = pt_text.strip_suffix(" contas") {
        if num.chars().all(|c| c.is_ascii_digit()) {
            return Cow::Owned(match lang {
                AppLanguage::En => format!("{} accts", num),
                AppLanguage::Es => format!("{} ctas", num),
                AppLanguage::Zh => format!("{} 账号", num),
                AppLanguage::Ja => format!("{} 件", num),
                _ => pt_text.to_string(),
            });
        }
    }
    if let Some(rest) = pt_text.strip_prefix("Por janela a ") {
        let s = rest.replace("Ilimitado", pick_lang(lang, "Ilimitado", "Unlimited", "Ilimitado", "无限制", "無制限"));
        return Cow::Owned(match lang {
            AppLanguage::En => format!("Per window @ {}", s),
            AppLanguage::Es => format!("Por ventana a {}", s),
            AppLanguage::Zh => format!("单窗口 @ {}", s),
            AppLanguage::Ja => format!("ウィンドウ単体 @ {}", s),
            _ => pt_text.to_string(),
        });
    }
    if let Some(rest) = pt_text.strip_prefix("Medição real agora (") {
        let s = rest.replace(" aberta(s))", pick_lang(lang, " aberta(s))", " open)", " abierta(s))", " 运行中)", " 起動中)"));
        return Cow::Owned(match lang {
            AppLanguage::En => format!("Live measurement ({}", s),
            AppLanguage::Es => format!("Medición real ahora ({}", s),
            AppLanguage::Zh => format!("当前实测 ({}", s),
            AppLanguage::Ja => format!("現在の実測 ({}", s),
            _ => pt_text.to_string(),
        });
    }
    if let Some(rest) = pt_text.strip_prefix("• 60 FPS: suporta até ") {
        let num = rest.trim_end_matches(" conta(s) simultânea(s).");
        return Cow::Owned(match lang {
            AppLanguage::En => format!("• 60 FPS: supports up to {} simultaneous account(s).", num),
            AppLanguage::Es => format!("• 60 FPS: soporta hasta {} cuenta(s) simultánea(s).", num),
            AppLanguage::Zh => format!("• 60 FPS: 最多可同时运行 {} 个账号。", num),
            AppLanguage::Ja => format!("• 60 FPS: 最大 {} アカウントを同時実行可能。", num),
            _ => pt_text.to_string(),
        });
    }
    if let Some(rest) = pt_text.strip_prefix("• 24 FPS Eco (480p): suporta até ") {
        let num = rest.trim_end_matches(" conta(s) em AFK.");
        return Cow::Owned(match lang {
            AppLanguage::En => format!("• 24 FPS Eco (480p): supports up to {} AFK account(s).", num),
            AppLanguage::Es => format!("• 24 FPS Eco (480p): soporta hasta {} cuenta(s) en AFK.", num),
            AppLanguage::Zh => format!("• 24 FPS 省电 (480p): 最多可挂机 {} 个账号。", num),
            AppLanguage::Ja => format!("• 24 FPS エコ (480p): 最大 {} アカウントの AFK が可能。", num),
            _ => pt_text.to_string(),
        });
    }
    if pt_text.contains("(GPU Intermediária)")
        || pt_text.contains("(GPU Forte)")
        || pt_text.contains("(GPU Dedicada)")
        || pt_text.contains("(GPU Integrada)")
    {
        let out = pt_text
            .replace("(GPU Forte)", pick_lang(lang, "(GPU Forte)", "(High-End GPU)", "(GPU Gama Alta)", "(高端显卡)", "(ハイエンド GPU)"))
            .replace("(GPU Intermediária)", pick_lang(lang, "(GPU Intermediária)", "(Mid-Range GPU)", "(GPU Gama Media)", "(中端显卡)", "(ミドルレンジ GPU)"))
            .replace("(GPU Dedicada)", pick_lang(lang, "(GPU Dedicada)", "(Dedicated GPU)", "(GPU Dedicada)", "(独立显卡)", "(専用 GPU)"))
            .replace("(GPU Integrada)", pick_lang(lang, "(GPU Integrada)", "(Integrated GPU)", "(GPU Integrada)", "(集成显卡)", "(内蔵 GPU)"));
        return Cow::Owned(out);
    }

    // ---- Tab 5 (Anti-AFK) dynamic patterns ----
    if let Some(rest) = pt_text.strip_prefix("Próximo pulso em ") {
        let s = rest.replace("Janela #", pick_lang(lang, "Janela #", "Window #", "Ventana #", "窗口 #", "ウィンドウ #"));
        return Cow::Owned(match lang {
            AppLanguage::En => format!("Next pulse in {}", s),
            AppLanguage::Es => format!("Próximo pulso en {}", s),
            AppLanguage::Zh => format!("下次脉冲倒计时 {}", s),
            AppLanguage::Ja => format!("次のパルスまで {}", s),
            _ => pt_text.to_string(),
        });
    }
    if let Some(rest) = pt_text.strip_prefix("Ativas: ") {
        let s = rest
            .replace(" aleatório", pick_lang(lang, " aleatório", " random", " aleatorio", " 随机", " ランダム"))
            .replace(" fixo", pick_lang(lang, " fixo", " fixed", " fijo", " 固定", " 固定"))
            .replace("Pulsos:", pick_lang(lang, "Pulsos:", "Pulses:", "Pulsos:", "脉冲:", "パルス:"))
            .replace("Último:", pick_lang(lang, "Último:", "Last:", "Último:", "上次:", "前回:"))
            .replace("Nunca", pick_lang(lang, "Nunca", "Never", "Nunca", "从未", "なし"))
            .replace("Há ", pick_lang(lang, "Há ", "", "Hace ", "", ""));
        return Cow::Owned(match lang {
            AppLanguage::En => format!("Active: {}", s),
            AppLanguage::Es => format!("Activas: {}", s),
            AppLanguage::Zh => format!("已启用: {}", s),
            AppLanguage::Ja => format!("有効: {}", s),
            _ => pt_text.to_string(),
        });
    }
    if let Some(rest) = pt_text.strip_prefix("Método: ") {
        let m = tr(lang, rest);
        return Cow::Owned(match lang {
            AppLanguage::En => format!("Method: {}", m),
            AppLanguage::Es => format!("Método: {}", m),
            AppLanguage::Zh => format!("方式: {}", m),
            AppLanguage::Ja => format!("方式: {}", m),
            _ => pt_text.to_string(),
        });
    }
    if let Some(rest) = pt_text.strip_prefix("Ação: Aleatória (base: ") {
        let inner = rest.trim_end_matches(')');
        let m = tr(lang, inner);
        return Cow::Owned(match lang {
            AppLanguage::En => format!("Action: Random (base: {})", m),
            AppLanguage::Es => format!("Acción: Aleatoria (base: {})", m),
            AppLanguage::Zh => format!("动作: 随机 (默认: {})", m),
            AppLanguage::Ja => format!("動作: ランダム (基本: {})", m),
            _ => pt_text.to_string(),
        });
    }
    if let Some(rest) = pt_text.strip_prefix("Ação: ") {
        let m = tr(lang, rest);
        return Cow::Owned(match lang {
            AppLanguage::En => format!("Action: {}", m),
            AppLanguage::Es => format!("Acción: {}", m),
            AppLanguage::Zh => format!("动作: {}", m),
            AppLanguage::Ja => format!("動作: {}", m),
            _ => pt_text.to_string(),
        });
    }
    if let Some(rest) = pt_text.strip_prefix("Janelas Ativas (") {
        return Cow::Owned(match lang {
            AppLanguage::En => format!("Active Windows ({}", rest),
            AppLanguage::Es => format!("Ventanas Activas ({}", rest),
            AppLanguage::Zh => format!("活动窗口 ({}", rest),
            AppLanguage::Ja => format!("アクティブウィンドウ ({}", rest),
            _ => pt_text.to_string(),
        });
    }

    // ---- Tab 6 (Performance & Overlay Editor) dynamic patterns ----
    if let Some(rest) = pt_text.strip_prefix("Canto: ") {
        let c = tr(lang, rest);
        return Cow::Owned(match lang {
            AppLanguage::En => format!("Corner: {}", c),
            AppLanguage::Es => format!("Esquina: {}", c),
            AppLanguage::Zh => format!("角落: {}", c),
            AppLanguage::Ja => format!("角: {}", c),
            _ => pt_text.to_string(),
        });
    }
    if let Some(prefix) = pt_text.strip_suffix("  (Em Jogo)") {
        return Cow::Owned(match lang {
            AppLanguage::En => format!("{}  (In Game)", prefix),
            AppLanguage::Es => format!("{}  (En Juego)", prefix),
            AppLanguage::Zh => format!("{}  (游戏中)", prefix),
            AppLanguage::Ja => format!("{}  (プレイ中)", prefix),
            _ => pt_text.to_string(),
        });
    }
    if let Some(prefix) = pt_text.strip_suffix(" (Padrão)") {
        let base = tr(lang, prefix);
        return Cow::Owned(match lang {
            AppLanguage::En => format!("{} (Default)", base),
            AppLanguage::Es => format!("{} (Estándar)", base),
            AppLanguage::Zh => format!("{} (默认)", base),
            AppLanguage::Ja => format!("{} (標準)", base),
            _ => pt_text.to_string(),
        });
    }
    if let Some(rest) = pt_text.strip_prefix("CAMADAS (") {
        return Cow::Owned(match lang {
            AppLanguage::En => format!("LAYERS ({}", rest),
            AppLanguage::Es => format!("CAPAS ({}", rest),
            AppLanguage::Zh => format!("图层 ({}", rest),
            AppLanguage::Ja => format!("レイヤー ({}", rest),
            _ => pt_text.to_string(),
        });
    }
    if let Some(rest) = pt_text.strip_prefix("Posição: ") {
        return Cow::Owned(match lang {
            AppLanguage::En => format!("Position: {}", rest),
            AppLanguage::Es => format!("Posición: {}", rest),
            AppLanguage::Zh => format!("位置: {}", rest),
            AppLanguage::Ja => format!("位置: {}", rest),
            _ => pt_text.to_string(),
        });
    }
    if let Some(rest) = pt_text.strip_prefix("Posição exata: ") {
        return Cow::Owned(match lang {
            AppLanguage::En => format!("Exact position: {}", rest),
            AppLanguage::Es => format!("Posición exacta: {}", rest),
            AppLanguage::Zh => format!("精确位置: {}", rest),
            AppLanguage::Ja => format!("正確な位置: {}", rest),
            _ => pt_text.to_string(),
        });
    }
    if let Some(rest) = pt_text.strip_prefix("HUD ativo: ") {
        let mut s = rest
            .replace(" janela(s) • Perfil: ", pick_lang(lang, " janela(s) • Perfil: ", " window(s) • Profile: ", " ventana(s) • Perfil: ", " 个窗口 • 配置: ", " ウィンドウ • プロフ: "));
        for (pt_p, en_p, es_p, zh_p, ja_p) in [
            ("Clássico", "Classic", "Clásico", "经典", "クラシック"),
            ("Só FPS", "FPS Only", "Solo FPS", "仅帧率", "FPSのみ"),
            ("Discreto", "Minimal", "Discreto", "极简", "ミニマル"),
            ("Completo", "Full", "Completo", "完整", "フル"),
            ("Barra Topo", "Top Bar", "Barra Sup.", "顶部栏", "上部バー"),
        ] {
            if s.ends_with(pt_p) {
                s = s.replace(pt_p, pick_lang(lang, pt_p, en_p, es_p, zh_p, ja_p));
            }
        }
        return Cow::Owned(match lang {
            AppLanguage::En => format!("Active HUD: {}", s),
            AppLanguage::Es => format!("HUD activo: {}", s),
            AppLanguage::Zh => format!("活动 HUD: {}", s),
            AppLanguage::Ja => format!("HUD 有効: {}", s),
            _ => pt_text.to_string(),
        });
    }
    for (pt_k, en_k, es_k, zh_k, ja_k) in [
        ("Valor • ", "Value • ", "Valor • ", "数值 • ", "数値 • "),
        ("Barra • ", "Bar • ", "Barra • ", "进度条 • ", "バー • "),
        ("Gráfico • ", "Graph • ", "Gráfico • ", "图表 • ", "グラフ • "),
        ("Caixa • ", "Box • ", "Caja • ", "背景框 • ", "ボックス • "),
        ("Texto • ", "Text • ", "Texto • ", "文本 • ", "テキスト • "),
        ("Relógio • ", "Clock • ", "Reloj • ", "时钟 • ", "時計 • "),
        ("Conta • ", "Account • ", "Cuenta • ", "账号 • ", "アカウント • "),
    ] {
        if let Some(rest) = pt_text.strip_prefix(pt_k) {
            let mut r = tr(lang, rest).into_owned();
            r = r
                .replace("Fundo (", pick_lang(lang, "Fundo (", "Background (", "Fondo (", "背景 (", "背景 ("))
                .replace("Hora local", pick_lang(lang, "Hora local", "Local time", "Hora local", "本地时间", "現在時刻"))
                .replace("Conta / Janela", pick_lang(lang, "Conta / Janela", "Account / Window", "Cuenta / Ventana", "账号 / 窗口", "アカウント / ウィンドウ"));
            if r == "Texto" {
                r = pick_lang(lang, "Texto", "Text", "Texto", "文本", "テキスト").to_string();
            }
            return Cow::Owned(format!("{}{}", pick_lang(lang, pt_k, en_k, es_k, zh_k, ja_k), r));
        }
    }
    if pt_text.ends_with("% em uso no sistema") {
        let pct = pt_text.trim_end_matches("% em uso no sistema");
        return Cow::Owned(match lang {
            AppLanguage::En => format!("{}% in use on system", pct),
            AppLanguage::Es => format!("{}% en uso en el sistema", pct),
            AppLanguage::Zh => format!("系统已用 {}%", pct),
            AppLanguage::Ja => format!("システム使用率 {}%", pct),
            _ => pt_text.to_string(),
        });
    }

    // ---- Tab 1 & Tab 4 account/profile summary lines & version rows ----
    if pt_text.contains(" • Gráf ") || pt_text.contains(" • Jogo Direto") || pt_text.contains(" • Som ") || pt_text.contains(" • Tela Cheia") {
        let out = pt_text
            .replace(" • Gráf Auto", pick_lang(lang, " • Gráf Auto", " • Gfx Auto", " • Gráf Auto", " • 自动画质", " • 画質自動"))
            .replace(" • Gráf ", pick_lang(lang, " • Gráf ", " • Gfx ", " • Gráf ", " • 画质 ", " • 画質 "))
            .replace(" • Jogo Direto", pick_lang(lang, " • Jogo Direto", " • Direct Join", " • Juego Directo", " • 直连游戏", " • ゲーム直行"))
            .replace(" • Som ", pick_lang(lang, " • Som ", " • Audio ", " • Sonido ", " • 音量 ", " • 音量 "))
            .replace(" • Tela Cheia", pick_lang(lang, " • Tela Cheia", " • Fullscreen", " • Pantalla Completa", " • 全屏", " • フルスクリーン"))
            .replace("FPS Global", pick_lang(lang, "FPS Global", "Global FPS", "FPS Global", "全局帧率", "共通 FPS"));
        return Cow::Owned(out);
    }
    if let Some(rest) = pt_text.strip_prefix("• Som: ") {
        let s = rest.replace("Sensib.:", pick_lang(lang, "Sensib.:", "Sens.:", "Sens.:", "灵敏度:", "感度:"));
        return Cow::Owned(match lang {
            AppLanguage::En => format!("• Audio: {}", s),
            AppLanguage::Es => format!("• Sonido: {}", s),
            AppLanguage::Zh => format!("• 音量: {}", s),
            AppLanguage::Ja => format!("• 音量: {}", s),
            _ => pt_text.to_string(),
        });
    }
    if pt_text.ends_with("  •  Instalada") {
        let prefix = pt_text.trim_end_matches("  •  Instalada");
        return Cow::Owned(match lang {
            AppLanguage::En => format!("{}  •  Installed", prefix),
            AppLanguage::Es => format!("{}  •  Instalada", prefix),
            AppLanguage::Zh => format!("{}  •  已安装", prefix),
            AppLanguage::Ja => format!("{}  •  導入済", prefix),
            _ => pt_text.to_string(),
        });
    }
    if pt_text.contains(" conta(s) selecionada(s) em Contas & Login") {
        let n = pt_text.split(' ').next().unwrap_or("0");
        return Cow::Owned(match lang {
            AppLanguage::En => format!("{} account(s) selected in Accounts & Login — click Apply to batch apply.", n),
            AppLanguage::Es => format!("{} cuenta(s) seleccionada(s) en Cuentas y Login — haz clic en Aplicar.", n),
            AppLanguage::Zh => format!("已在“账号与登录”中选择 {} 个账号 — 点击“应用”批量应用。", n),
            AppLanguage::Ja => format!("「アカウント」で {} 件選択中 — 「適用」で一括適用できます。", n),
            _ => pt_text.to_string(),
        });
    }

    // ---- Activity log lines (e.g. "[HH:MM:SS] (Multi-Instância) ...") ----
    if pt_text.starts_with('[') && pt_text.contains("] (") {
        if let Some(end_ts) = pt_text.find("] (") {
            let ts_part = &pt_text[..=end_ts]; // "[HH:MM:SS]"
            let after = &pt_text[end_ts + 3..];
            if let Some(end_cat) = after.find(") ") {
                let cat = &after[..end_cat];
                let msg = &after[end_cat + 2..];
                let t_cat = match cat {
                    "Multi-Instância" => pick_lang(lang, "Multi-Instância", "Multi-Instance", "Multi-Instancia", "多开管理", "マルチ起動"),
                    "Sistema" => pick_lang(lang, "Sistema", "System", "Sistema", "系统", "システム"),
                    "Demonstração" => pick_lang(lang, "Demonstração", "Demo", "Demo", "演示", "デモ"),
                    "Ação" => pick_lang(lang, "Ação", "Action", "Acción", "操作", "操作"),
                    "Erro" => pick_lang(lang, "Erro", "Error", "Error", "错误", "エラー"),
                    "Anti-AFK" => pick_lang(lang, "Anti-AFK", "Anti-AFK", "Anti-AFK", "防挂机", "AFK 防止"),
                    other => other,
                };
                let t_msg = translate_log_message(lang, msg);
                return Cow::Owned(format!("{} ({}) {}", ts_part, t_cat, t_msg));
            }
        }
    }

    Cow::Borrowed(pt_text)
}

fn translate_mutex_status(lang: AppLanguage, status: &str) -> String {
    if status == "Desativado" {
        return pick_lang(lang, "Desativado", "Disabled", "Desactivado", "已关闭", "無効").to_string();
    }
    if status == "Ativo (Mutex ROBLOX_singletonEvent bloqueando fechamento de instâncias)" {
        return pick_lang(
            lang,
            status,
            "Active (ROBLOX_singletonEvent mutex blocking instance closures)",
            "Activo (Mutex ROBLOX_singletonEvent bloqueando cierre de instancias)",
            "已开启 (ROBLOX_singletonEvent 互斥锁正在阻止关闭实例)",
            "有効 (ROBLOX_singletonEvent Mutex が終了をブロック中)",
        )
        .to_string();
    }
    if status == "Ativo (Mutex ROBLOX_singletonEvent compartilhado — múltiplas contas liberadas)" {
        return pick_lang(
            lang,
            status,
            "Active (Shared ROBLOX_singletonEvent mutex — multiple accounts enabled)",
            "Activo (Mutex ROBLOX_singletonEvent compartido — múltiples cuentas habilitadas)",
            "已开启 (共享 ROBLOX_singletonEvent 互斥锁 — 已允许多个账号)",
            "有効 (共有 ROBLOX_singletonEvent Mutex — マルチ起動許可済)",
        )
        .to_string();
    }
    if let Some(rest) = status.strip_prefix("Ativo (Mutex ROBLOX_singletonEvent assumido; ") {
        let n = rest.split(' ').next().unwrap_or("1");
        return match lang {
            AppLanguage::En => format!("Active (ROBLOX_singletonEvent mutex acquired; {} previous handle(s) cleared)", n),
            AppLanguage::Es => format!("Activo (Mutex ROBLOX_singletonEvent asumido; {} handle(s) anterior(es) limpiado(s))", n),
            AppLanguage::Zh => format!("已开启 (已接管 ROBLOX_singletonEvent 互斥锁；已清理 {} 个旧句柄)", n),
            AppLanguage::Ja => format!("有効 (ROBLOX_singletonEvent Mutex 取得済・旧ハンドル {} 件クリア)", n),
            _ => status.to_string(),
        };
    }
    if status.starts_with("Falhou: feche as janelas do Roblox") {
        return pick_lang(
            lang,
            status,
            "Failed: close Roblox windows before enabling (ROBLOX_singletonEvent in use)",
            "Error: cierra las ventanas de Roblox antes de activar (ROBLOX_singletonEvent en uso)",
            "失败: 开启前请先关闭 Roblox 窗口 (ROBLOX_singletonEvent 正被占用)",
            "失敗: 有効化前に Roblox を閉じてください (ROBLOX_singletonEvent 使用中)",
        )
        .to_string();
    }
    status.to_string()
}

fn translate_log_message(lang: AppLanguage, msg: &str) -> String {
    let mutex_try = translate_mutex_status(lang, msg);
    if mutex_try != msg {
        return mutex_try;
    }
    if msg == "Modo demonstração ativo (contas simuladas — nenhum dado real foi lido ou alterado)." {
        return pick_lang(
            lang,
            msg,
            "Demo mode active (simulated accounts — no real data was read or modified).",
            "Modo demostración activo (cuentas simuladas — ningún dato real fue leído o alterado).",
            "演示模式已开启（模拟账号 — 未读取或修改任何真实数据）。",
            "デモモード有効（模擬アカウント — 実データの読取・変更なし）。",
        )
        .to_string();
    }
    if let Some(rest) = msg.strip_prefix("RbxMulti Manager iniciado. ") {
        // "<A> instalação(ões) Roblox e <B> instância(s) detectadas."
        let nums: Vec<&str> = rest
            .split(|c: char| !c.is_ascii_digit())
            .filter(|s| !s.is_empty())
            .collect();
        if nums.len() >= 2 {
            return match lang {
                AppLanguage::En => format!("RbxMulti Manager started. {} Roblox install(s) and {} instance(s) detected.", nums[0], nums[1]),
                AppLanguage::Es => format!("RbxMulti Manager iniciado. {} instalación(es) de Roblox y {} instancia(s) detectadas.", nums[0], nums[1]),
                AppLanguage::Zh => format!("RbxMulti Manager 已启动。检测到 {} 个 Roblox 安装和 {} 个运行实例。", nums[0], nums[1]),
                AppLanguage::Ja => format!("RbxMulti Manager を起動しました。Roblox {} 件とインスタンス {} 件を検出。", nums[0], nums[1]),
                _ => msg.to_string(),
            };
        }
    }
    if msg == "Pulso de verificação executado com sucesso." {
        return pick_lang(
            lang,
            msg,
            "Verification pulse executed successfully.",
            "Pulso de verificación ejecutado con éxito.",
            "验证脉冲执行成功。",
            "確認パルスが正常に実行されました。",
        )
        .to_string();
    }
    msg.to_string()
}
