#![cfg_attr(all(windows, not(test)), windows_subsystem = "windows")]
mod config;
mod platform;
#[cfg(windows)]
mod startup;
mod tray;

use std::path::PathBuf;

use cat_core::i18n::{Language, current_locale};
use cat_core::tr;
use tracing_subscriber::EnvFilter;

use crate::config::AppConfig;

// Opt-in automated test. Only synthetic input, no tray/hotkeys and no
// surfaces on the user's desktop. The regular single-instance path is unchanged.
pub fn benchmark() -> bool {
    static FLAG: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *FLAG.get_or_init(|| {
        std::env::args_os()
            .nth(1)
            .is_some_and(|a| a == "--smooth-bench")
    })
}
pub fn managed() -> bool {
    static FLAG: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *FLAG.get_or_init(|| std::env::args_os().any(|a| a == "--smooth-bridge") || benchmark())
}
// Versioned extension contract. stdout stays line-oriented in managed mode.
fn smooth_info() -> serde_json::Value {
    serde_json::json!({
        "protocol": 1,
        "capabilities":{"characters":26,"toys":9,"room_size":[50,120],"scene_points":5},
        "version": concat!(env!("CARGO_PKG_VERSION"), "-smooth.541"),
        "options": [
            {"key":"bounce","label":"Ball rebound","choices":["Soft","Normal","Springy"],"default":1},
            {"key":"idle_motion","label":"Idle animation","choices":["Adaptive","Full FPS"],"default":0}
        ]
    })
}
fn main() {
    if std::env::args_os()
        .nth(1)
        .is_some_and(|s| s == "--smooth-info")
    {
        println!("{}", smooth_info());
        return;
    }
    if managed() {
        println!("hello {}", smooth_info());
    }
    let mut config_arg = None;
    let mut help = false;
    let mut args = std::env::args_os().skip(1);
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("-c" | "--config") => {
                if let Some(p) = args.next() {
                    config_arg = Some(PathBuf::from(p));
                }
            }
            Some("-h" | "--help") => help = true,
            _ => {}
        }
    }

    #[cfg(windows)]
    if !help {
        if !benchmark() && startup::already_open() {
            if managed() {
                std::process::exit(12);
            }
            return;
        }
        if let Ok(path) = std::env::current_exe()
            && let Some(dir) = path.parent()
        {
            let _ = std::env::set_current_dir(dir);
        }
    }
    if !help && !managed() {
        let filter = EnvFilter::try_from_default_env()
            .unwrap_or_else(|_| EnvFilter::new("info,wgpu_core=warn,wgpu_hal=warn,naga=warn"));
        tracing_subscriber::fmt().with_env_filter(filter).init();
    }

    let (config, resolved_path) = if managed() {
        (AppConfig::default(), None)
    } else {
        AppConfig::load(config_arg.as_deref())
    };
    if help {
        print_help();
        return;
    }

    if let Err(err) = platform::run(config, resolved_path) {
        tracing::error!(%err, "{}", tr!(
            "cat-cursor 运行终止",
            "cat-cursor が異常終了しました",
            "cat-cursor stopped unexpectedly",
        ));
        #[cfg(windows)]
        if !managed() {
            startup::notify(&err);
        }
        std::process::exit(1);
    }
}

fn print_help() {
    let locale = current_locale();
    let description = locale.text(
        "跟随光标的桌面猫咪",
        "カーソルを追いかけるデスクトップの猫",
        "A desktop cat that follows your pointer",
    );
    let usage = locale.text("用法", "使い方", "Usage");
    let settings = locale.text(
        "在托盘的「语言 / Language」菜单中选择语言，或在配置文件的 [display] 下设置 language。",
        "トレイの「言語 / Language」メニューまたは設定ファイルの [display] にある language で表示言語を変更できます。",
        "Choose Language in the tray menu or set language under [display] in your configuration file.",
    );
    let config = locale.text(
        "指定配置文件",
        "設定ファイルを指定",
        "Use this configuration file",
    );
    let help = locale.text("显示帮助", "ヘルプを表示", "Show help");
    println!(
        "cat-cursor — {description}\n\n{usage}\n  cat-cursor [--config <config.toml>] [--help]"
    );
    println!("\n  -c, --config <config.toml>  {config}\n  -h, --help                  {help}");
    println!("\n{settings}");
    for language in Language::ALL {
        println!("  {:6} {}", language.code(), language.label(locale));
    }
}
