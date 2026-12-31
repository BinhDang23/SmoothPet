use smooth_core::config::Studio;
use std::{
    io::Write,
    process::{Child, Command, Stdio},
};
pub const FIELDS: [&str; 12] = ["morning", "day", "evening", "night", "busy", "silent", "music", "hex", "png", "meta", "fill", "stroke"];
pub const COATS: [&str; 11] = ["black", "orange", "tuxedo", "calico", "siamese", "white", "maine_coon", "dog", "hamster", "rabbit", "goose"];
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Choice {
    pub key: String,
    pub label: String,
    pub choices: Vec<String>,
    pub default: i32,
}
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Info {
    pub version: String,
    pub options: Vec<Choice>,
}
pub fn describe(line: &str) -> Option<Info> {
    if line.len() > 16384 {
        return None;
    }
    let obj: serde_json::Value = serde_json::from_str(line).ok()?;
    if obj.get("protocol")?.as_u64() != Some(1) {
        return None;
    }
    let version = obj.get("version")?.as_str()?;
    if version.is_empty() || version.len() > 48 || !version.bytes().all(|c| c.is_ascii_alphanumeric() || b".-+".contains(&c)) {
        return None;
    }
    let mut options = vec![];
    let clean = |s: &str, n| !s.trim().is_empty() && s.chars().count() <= n && !s.chars().any(char::is_control);
    for option in obj["options"].as_array()?.iter().take(16) {
        let key = option["key"].as_str()?;
        if key.is_empty() || key.len() > 32 || !key.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_') {
            return None;
        }
        let key = format!("pc_{key}");
        let label = option["label"].as_str()?;
        if !clean(label, 36) || options.iter().any(|o: &Choice| o.key == key) {
            return None;
        }
        let choices: Vec<String> = option["choices"].as_array()?.iter().map(|c| c.as_str().map(String::from)).collect::<Option<_>>()?;
        let default = option["default"].as_u64()?;
        if !(2..=4).contains(&choices.len()) || choices.iter().any(|s| !clean(s, 14)) || default >= choices.len() as u64 {
            return None;
        }
        options.push(Choice { key, label: label.to_owned(), choices, default: default as i32 });
    }
    Some(Info { version: version.into(), options })
}
fn settings(s: &Studio) -> String {
    let extras: std::collections::BTreeMap<_, _> = s.values.iter().filter_map(|(k, v)| Some((k.strip_prefix("pc_")?, *v))).collect();
    let n = |k, d, lo, hi| s.get(k, d).clamp(lo, hi);
    let rgba = |k, default| {
        let c = smooth_core::color::Color::parse(s.line(k)).unwrap_or(default);
        [c.r, c.g, c.b, c.a]
    };
    let ball = n("ball", 0, 0, 4) + 5 * n("hidden_ball", 0, 0, 1);
    serde_json::json!({
 "room_size":n("room_size",80,50,120),"pet_variant":n("coat",0,0,21),"toy_variant":n("ball",0,0,8),"adaptive":s.get("adaptive",1)!=0,"world":s.get("world",1)!=0,"extras":extras,"room_cat":n("room_cat",120,10,600),"room_goose":n("room_goose",90,10,600),"volume":n("volume",50,0,100),
 "display":{"show_cat":s.get("hide",0)==0,"fps_limit":n("fps",60,15,60),"language":(["en","ja","zh-CN","auto"][n("language",0,0,3) as usize])},
 "skin":{"preset":COATS[if n("coat",0,0,21)>10{7}else{n("coat",0,0,10) as usize}],"low_power":s.get("eco",0)!=0,"ball":[ball,n("ball_color",0,0,7),n("ball_size",1,0,2)],"groom_seconds":([40,20,60,0][n("groom",0,0,3) as usize]),"sprite_png":s.line("png"),"sprite_meta":s.line("meta")},
 "cat":{"scale":n("scale",100,35,300) as f32/100.,"offset_x":n("x",0,-150,150),"offset_y":n("y",0,-150,150),"spring_stiffness":n("spring",170,20,800),"spring_damping":n("damping",205,40,1200) as f32/10.,"sit_after_secs":n("sit",10,0,200) as f32/10.,"idle_sleep_secs":n("sleep",22,1,600) as f32/10.},
 "dot":{"mode":(["off","smart","always"][n("dot",0,0,2) as usize]),"radius":n("radius",4,1,32),"stroke_width":n("outline",1,0,8),"fill_rgba":rgba("fill",smooth_core::color::Color::WHITE),"stroke_rgba":rgba("stroke",smooth_core::color::Color::BLACK)}
 }).to_string()
}
#[derive(Default)]
pub struct Bridge {
    child: Option<Child>,
    pub info: Info,
    retiring: Option<Child>,
    last: String,
    failed: bool,
    events: Option<std::sync::mpsc::Receiver<String>>,
    key: String,
    ready: bool,
    pub play: bool,
    scene: String,
    retries: u8,
    pub retry_at: Option<std::time::Instant>,
}
impl Bridge {
    pub fn alive(&self) -> bool {
        self.child.is_some()
    }
    pub fn stopping(&self) -> bool {
        self.retiring.is_some()
    }
    pub fn scene(&mut self, line: String) {
        if !self.ready || self.info.version.is_empty() || self.scene == line {
            return;
        }
        if let Some(pipe) = self.child.as_mut().and_then(|c| c.stdin.as_mut()) {
            if writeln!(pipe, "{line}").is_ok() {
                self.scene = line;
            }
        }
    }
    pub fn apply(&mut self, s: &Studio, cmd: &str) -> String {
        // Never sleep on the shell thread while the child releases its mutex.
        if let Some(c) = &mut self.retiring {
            if matches!(c.try_wait(), Ok(None)) {
                return if s.get("cursor", 0) == 0 { "Off" } else { "Restarting…" }.into();
            }
            self.retiring = None;
        }
        if s.get("cursor", 0) == 0 {
            self.failed = false;
            self.retries = 0;
            self.retry_at = None;
            if let Some(mut c) = self.child.take() {
                c.stdin.take();
                self.retiring = Some(c);
            }
            return "Off".into();
        }
        if let Some(c) = &mut self.child {
            if let Ok(Some(exit)) = c.try_wait() {
                self.child = None;
                self.failed = true;
                if self.retries < 3 {
                    self.retries += 1;
                    self.retry_at = Some(std::time::Instant::now() + std::time::Duration::from_secs(1 << self.retries));
                }
                return format!("Stopped ({exit}). Close older PetCursor and retry.");
            }
        }
        if self.child.is_none() {
            if cmd == "retry" {
                self.retries = 0;
                self.retry_at = None;
            }
            if self.failed && cmd != "retry" && self.retry_at.is_none_or(|t| std::time::Instant::now() < t) {
                return "Check PetCursor.exe and close any older instance. Retry.".into();
            }
            self.last.clear();
            self.scene.clear();
            self.retry_at = None;
            let result = std::env::current_exe()
                .and_then(|p| Command::new(p.with_file_name("PetCursor.exe")).arg("--smooth-bridge").env_remove("CAT_TEST_10S").stdin(Stdio::piped()).stdout(Stdio::piped()).spawn());
            match result {
                Ok(mut c) => {
                    use std::io::BufRead;
                    let (tx, rx) = std::sync::mpsc::channel();
                    let out = c.stdout.take().unwrap();
                    std::thread::spawn(move || {
                        for line in std::io::BufReader::new(out).lines().map_while(Result::ok) {
                            if tx.send(line).is_err() {
                                break;
                            }
                        }
                    });
                    self.info = Info::default();
                    self.events = Some(rx);
                    self.ready = false;
                    self.key.clear();
                    self.child = Some(c);
                    self.failed = false
                }
                Err(e) => {
                    self.failed = true;
                    return e.to_string();
                }
            }
        }
        let cfg = settings(s);
        let pipe = self.child.as_mut().unwrap().stdin.as_mut().unwrap();
        if cfg != self.last || cmd == "reload" {
            if writeln!(pipe, "{cfg}").is_err() {
                return "Connection lost".into();
            }
            self.last = cfg;
        }
        if !cmd.is_empty() && writeln!(pipe, "{cmd}").is_err() {
            return "Command failed".into();
        }
        if let Some(events) = &self.events {
            for line in events.try_iter() {
                if let Some(info) = line.strip_prefix("hello ").and_then(describe) {
                    self.info = info;
                }
                if let Some(key) = line.strip_prefix("shortcut ") {
                    self.key = key.to_string()
                }
                if line == "play island" {
                    self.play = true;
                }
                if line.starts_with("applied ") {
                    self.ready = true;
                    self.retries = 0;
                }
            }
        }
        if self.ready { if self.info.version.is_empty() { format!("Running · {}", self.key) } else { format!("Running · {} · {}", self.info.version, self.key) } } else { "Starting…".into() }
    }
}
#[test]
fn extension_contract() {
    let line = r#"{"protocol":1,"version":"1.4.0","options":[{"key":"bounce","label":"Bounce","choices":["Soft","Firm"],"default":1}]}"#;
    let info = describe(line).unwrap();
    assert_eq!(info.options[0].key, "pc_bounce");
    let mut s = Studio::default();
    s.values.insert("pc_bounce".into(), 0);
    let obj: serde_json::Value = serde_json::from_str(&settings(&s)).unwrap();
    assert_eq!(obj["extras"]["bounce"], 0);
    assert!(describe(&line.replace("protocol\":1", "protocol\":2")).is_none());
    assert!(describe(&line.replace("bounce", "../x")).is_none());
    assert!(describe(&line.replace("default\":1", "default\":4")).is_none());
}
#[test]
fn cursor_schema() {
    let mut s = Studio::default();
    for i in 0..22 {
        s.values.insert("coat".into(), i);
        let v: serde_json::Value = serde_json::from_str(&settings(&s)).unwrap();
        assert_eq!(v["skin"]["preset"], COATS[if i > 10 { 7 } else { i as usize }]);
        assert_eq!(v["pet_variant"], i);
        assert_eq!(v["room_size"], 80);
        for toy in 0..9 {
            s.values.insert("ball".into(), toy);
            let opts: serde_json::Value = serde_json::from_str(&settings(&s)).unwrap();
            assert_eq!(opts["toy_variant"], toy);
            assert!(opts["skin"]["ball"][0].as_u64().unwrap() < 5);
        }
        assert_eq!(v["skin"]["ball"][2], 1);
    }
}

#[test]
#[ignore = "Requires the bundled PetCursor.exe next to the test binary and an interactive desktop"]
fn managed_windows_smoke() {
    let mut b = Bridge::default();
    let mut s = Studio::default();
    s.values.insert("volume".into(), 0);
    s.values.insert("coat".into(), 9);
    s.values.insert("scale".into(), 35);
    for _ in 0..2 {
        s.values.insert("cursor".into(), 1);
        b.apply(&s, "");
        let id = b.child.as_ref().unwrap().id();
        for coat in [9, 1, 10, 6] {
            s.values.insert("coat".into(), coat);
            b.ready = false;
            b.apply(&s, "reload");
            for _ in 0..50 {
                std::thread::sleep(std::time::Duration::from_millis(100));
                let status = b.apply(&s, "");
                if b.ready {
                    println!("{status} · pid {id} · coat {coat}");
                    break;
                }
            }
            assert!(b.ready);
            assert_eq!(id, b.child.as_ref().unwrap().id());
        }
        s.values.insert("cursor".into(), 0);
        assert_eq!(b.apply(&s, ""), "Off");
        assert!(!b.alive());
        std::thread::sleep(std::time::Duration::from_millis(350));
    }
}
