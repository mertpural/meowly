//! Ayarlar: %APPDATA%\Meowly\settings.json (Mac'te UserDefaults). Yalnızca değişince yazılır.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

fn yes() -> bool { true }
fn sys() -> String { "system".into() }

#[derive(Serialize, Deserialize, Clone)]
pub struct Settings {
    /// Kedi penceresinin sol üst köşesi (fiziksel piksel, ekran koordinatı).
    #[serde(default)] pub cat_home: Option<[i32; 2]>,
    #[serde(default)] pub cat_in_box: bool,
    #[serde(default)] pub cat_name: Option<String>,
    /// Tanıtım turu gösterildi (Mac: tourDone). Yalnızca ad ilk kez girilince bir kez çıkar.
    #[serde(default)] pub tour_done: bool,
    /// Takvim katmanı. Windows izin sormadan erişim verdiği için varsayılan kapalı; kullanıcı açınca okunur.
    #[serde(default)] pub calendar_on: bool,
    /// Günlük'teki izin kartı kapatıldı (Mac: logNudgeHidden).
    #[serde(default)] pub log_nudge_hidden: bool,
    /// Yıldız ricası (Mac: firstUseAt, starAskState 0 sorulmadı / 1 "sonra" / 2 bitti, starAskAt).
    #[serde(default)] pub first_use_at: f64,
    #[serde(default)] pub star_state: u8,
    #[serde(default)] pub star_ask_at: f64,
    #[serde(default = "sys")] pub language: String,
    #[serde(default = "yes")] pub cat_bubbles: bool,
    #[serde(default = "yes")] pub bubble_work: bool,
    #[serde(default = "yes")] pub bubble_break: bool,
    #[serde(default = "yes")] pub bubble_daily: bool,
    #[serde(default = "yes")] pub bubble_record: bool,
    #[serde(default = "yes")] pub bubble_chat: bool,
    #[serde(default)] pub cat_record_day: Option<i64>,
    #[serde(default)] pub cat_record: u64,
    #[serde(default)] pub cat_daily_day: Option<i64>,
    /// Token toplamlarına cache okumaları da eklensin mi (varsayılan kapalı).
    #[serde(default)] pub include_cache: bool,
    /// Açık sağlayıcılar (varsayılan yalnızca Claude).
    #[serde(default = "claude_only")] pub enabled: Vec<String>,
    /// "Limiti Claude Code komutuyla ölç" (varsayılan açık).
    #[serde(default = "yes")] pub cli_probe: bool,
    /// "Claude oturumunu otomatik yenile" (varsayılan açık).
    #[serde(default = "yes")] pub refresh_login: bool,
    /// Otomatik yenileme aralığı (sn); 0 = yalnızca elle. Varsayılan 30 sn.
    #[serde(default = "thirty")] pub sync_interval: u64,
    /// Görünüm: Açık (false) / Koyu (true). Pencere, açılır pencere ve şerit birlikte değişir.
    #[serde(default)] pub dark: bool,
    /// Şeridin durduğu ekran (monitörün kalıcı kimliği); boş = ana ekran. Monitör yoksa ana ekranda durur.
    #[serde(default)] pub strip_monitor: String,
    /// Şeritte "5s" / "H" etiketleri.
    #[serde(default = "yes")] pub show_tags: bool,
    #[serde(default = "yes")] pub show_five: bool,
    #[serde(default = "yes")] pub show_week: bool,
    /// Gösterge stili: percent, bar, barPercent, ring, dot, battery, segments.
    #[serde(default = "pct")] pub style_five: String,
    #[serde(default = "pct")] pub style_week: String,
    /// "Bitiş tahmini notu".
    #[serde(default = "yes")] pub show_forecast: bool,
    /// Açılır penceredeki seçili sekme ("all" ya da sağlayıcı).
    #[serde(default = "all")] pub selected_tab: String,
    /// Kullanım: ısı haritası sağlayıcıya göre renkli mi (varsayılan evet).
    #[serde(default = "yes")] pub heat_by_provider: bool,
    /// Kullanım: projeler kartının süresi (30, 90; 0 = tümü).
    #[serde(default)] pub projects_days: i64,
    /// "Günlükte commit'leri göster" (varsayılan açık).
    #[serde(default = "yes")] pub journal_commits: bool,
    /// Günlük: "ai" ya da "pc".
    #[serde(default = "ai")] pub diary_mode: String,
    /// Bildirim ve otomasyon (Mac varsayılanları).
    #[serde(default = "yes")] pub notifications_on: bool,
    #[serde(default)] pub login_item_on: bool,
    #[serde(default = "yes")] pub show_next_start: bool,
    #[serde(default = "yes")] pub weekly_summary: bool,
    /// "Claude limitini Claude Code'dan al" (durum satırı); yalnızca kullanıcı açarsa.
    #[serde(default)] pub statusline_on: bool,
    /// Claude pencere başlatıcı (varsayılan kapalı).
    #[serde(default)] pub starter_on: bool,
    /// Bilgisayar günlüğü katmanları (hepsi varsayılan açık).
    #[serde(default = "yes")] pub log_apps: bool,
    #[serde(default = "yes")] pub log_titles: bool,
    #[serde(default = "yes")] pub log_sites: bool,
    #[serde(default = "yes")] pub log_files: bool,
    #[serde(default = "yes")] pub log_calendar: bool,
    /// GitHub profil kartı.
    #[serde(default)] pub gh_on: bool,
    #[serde(default)] pub gh_user: String,
    #[serde(default = "daily")] pub gh_interval: String,
    #[serde(default = "yes")] pub gh_split: bool,
    #[serde(default = "yes")] pub gh_dark: bool,
    /// Son başarılı gönderim, son deneme, gönderilen kartın SHA-256 özeti, son durum metni (Mac: ghLastPush, ghLastTry, ghLastHash, ghStatus).
    #[serde(default)] pub gh_last_push: f64,
    #[serde(default)] pub gh_last_try: f64,
    #[serde(default)] pub gh_last_hash: String,
    #[serde(default)] pub gh_status: String,
    /// Güncellemeleri kendiliğinden denetle.
    #[serde(default = "yes")] pub update_check: bool,
}

fn daily() -> String { "daily".into() }

fn ai() -> String { "ai".into() }

fn pct() -> String { "percent".into() }
fn all() -> String { "all".into() }

fn claude_only() -> Vec<String> { vec!["claude".into()] }
fn thirty() -> u64 { 30 }

impl Settings {
    pub fn is_enabled(&self, p: &str) -> bool { self.enabled.iter().any(|e| e == p) }
}

impl Default for Settings {
    fn default() -> Self { serde_json::from_str("{}").unwrap() }
}

pub fn data_dir() -> PathBuf {
    let base = std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."));
    let d = base.join("Meowly");
    let _ = std::fs::create_dir_all(&d);
    d
}

// MARK: Dosya erişimi — atomik yazma, yedek, bozuk dosya kurtarma
//
// Eski sorun: ana süreç ve arayüz süreci aynı `settings.json.tmp` adına yazıp yeniden adlandırıyordu; biri dosyayı keserken
// (truncate) öbürünün rename'i boş dosyayı yerine koyabiliyordu (settings.json 0 bayt). Yazılan veri diske zorlanmadığı için
// süreç öldürülürse/elektrik giderse de sıfır uzunlukta kalabiliyordu. Her süreç ayrıca eski belleğiyle öbürünün değişikliğini ezebiliyordu.

fn main_path(dir: &std::path::Path) -> PathBuf { dir.join("settings.json") }
fn bak_path(dir: &std::path::Path) -> PathBuf { dir.join("settings.json.bak") }

/// Boş ya da bozuksa yok.
fn parse(t: &str) -> Option<Settings> {
    if t.trim().is_empty() { return None; }
    serde_json::from_str(t).ok()
}

fn read_valid(p: &std::path::Path) -> Option<Settings> { std::fs::read_to_string(p).ok().and_then(|t| parse(&t)) }

/// Süreçler arası kilit (adlandırılmış mutex): okuma-değiştirme-yazma tek seferde tek süreçte olur. Kilit 3 sn içinde alınamazsa
/// (takılmış bir süreç) kilitsiz devam edilir; yazma yine atomik olduğundan dosya bozulmaz.
struct FileLock(Option<windows::Win32::Foundation::HANDLE>);
impl FileLock {
    fn acquire() -> FileLock {
        use windows::core::w;
        use windows::Win32::System::Threading::{CreateMutexW, WaitForSingleObject};
        unsafe {
            let Ok(h) = CreateMutexW(None, false, w!("Local\\MeowlySettingsLock")) else { return FileLock(None) };
            let r = WaitForSingleObject(h, 3000);
            if r.0 == 0 || r.0 == 0x80 { FileLock(Some(h)) } else { let _ = windows::Win32::Foundation::CloseHandle(h); FileLock(None) }
        }
    }
}
impl Drop for FileLock {
    fn drop(&mut self) {
        if let Some(h) = self.0 {
            unsafe { let _ = windows::Win32::System::Threading::ReleaseMutex(h); let _ = windows::Win32::Foundation::CloseHandle(h); }
        }
    }
}

/// Diskten yükler: ana dosya geçerliyse o; boş/bozuksa bozuk dosya `settings.json.broken-<zaman>` adıyla saklanır ve
/// `.bak`'tan açılır; o da yoksa None (çağıran varsayılanla çalışır; yedeğin ve bozuk kopyanın üzerine yazılmaz).
fn load_dir(dir: &std::path::Path) -> Option<Settings> {
    let main = main_path(dir);
    if let Some(s) = read_valid(&main) { return Some(s); }
    if let Ok(m) = std::fs::metadata(&main) {
        if m.len() > 0 {
            let ts = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
            let _ = std::fs::rename(&main, dir.join(format!("settings.json.broken-{ts}")));
        }
    }
    read_valid(&bak_path(dir))
}

/// Atomik yazma: benzersiz geçici dosyaya yaz, diske zorla, önceki geçerli dosyayı `.bak` yap, sonra
/// MoveFileExW(REPLACE_EXISTING | WRITE_THROUGH) ile yerine koy. Hata olursa ana dosya olduğu gibi kalır.
fn write_atomic(dir: &std::path::Path, text: &str) -> std::io::Result<()> {
    use std::io::Write;
    use std::sync::atomic::{AtomicU32, Ordering};
    static N: AtomicU32 = AtomicU32::new(0);
    if text.trim().len() < 2 { return Err(std::io::Error::new(std::io::ErrorKind::InvalidInput, "boş ayar")); }
    let main = main_path(dir);
    let tmp = dir.join(format!("settings.json.{}.{}.tmp", std::process::id(), N.fetch_add(1, Ordering::Relaxed)));
    {
        let mut f = std::fs::File::create(&tmp)?;
        f.write_all(text.as_bytes())?;
        f.sync_all()?;
    }
    // Önceki geçerli dosya yedeklenir (bozuk/boş dosya yedeği ezmez).
    if read_valid(&main).is_some() { let _ = std::fs::copy(&main, bak_path(dir)); }
    if let Err(e) = commit(&tmp, &main) { let _ = std::fs::remove_file(&tmp); return Err(e); }
    Ok(())
}

/// Başka küçük JSON dosyaları için aynı atomik yazma (benzersiz geçici dosya, diske zorla, MoveFileEx).
pub fn write_file_atomic(path: &std::path::Path, text: &str) -> std::io::Result<()> { write_bytes_atomic(path, text.as_bytes()) }

pub fn write_bytes_atomic(path: &std::path::Path, data: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    use std::sync::atomic::{AtomicU32, Ordering};
    static N: AtomicU32 = AtomicU32::new(0);
    let tmp = path.with_extension(format!("{}.{}.tmp", std::process::id(), N.fetch_add(1, Ordering::Relaxed)));
    {
        let mut f = std::fs::File::create(&tmp)?;
        f.write_all(data)?;
        f.sync_all()?;
    }
    if let Err(e) = commit(&tmp, path) { let _ = std::fs::remove_file(&tmp); return Err(e); }
    Ok(())
}

fn commit(tmp: &std::path::Path, main: &std::path::Path) -> std::io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    use windows::core::PCWSTR;
    use windows::Win32::Storage::FileSystem::{MoveFileExW, MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH};
    let w = |p: &std::path::Path| p.as_os_str().encode_wide().chain(std::iter::once(0)).collect::<Vec<u16>>();
    let (a, b) = (w(tmp), w(main));
    unsafe { MoveFileExW(PCWSTR(a.as_ptr()), PCWSTR(b.as_ptr()), MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH) }
        .map_err(|e| std::io::Error::from_raw_os_error((e.code().0 & 0xffff) as i32))
}

fn store() -> &'static Mutex<Settings> {
    static S: OnceLock<Mutex<Settings>> = OnceLock::new();
    S.get_or_init(|| {
        let _l = FileLock::acquire();
        Mutex::new(load_dir(&data_dir()).unwrap_or_default())
    })
}

pub fn get() -> Settings { store().lock().unwrap().clone() }

/// Diğer süreç ayar dosyasını değiştirdi: yeniden oku. Boş/bozuk dosyada bellekteki değer korunur.
pub fn reload() {
    let _l = FileLock::acquire();
    if let Some(s) = read_valid(&main_path(&data_dir())) { *store().lock().unwrap() = s; }
}

pub fn update(f: impl FnOnce(&mut Settings)) {
    let _l = FileLock::acquire();
    let dir = data_dir();
    let mut g = store().lock().unwrap();
    // Öbür sürecin değişikliklerini ezmemek için önce diskteki geçerli sürüm alınır.
    if let Some(disk) = read_valid(&main_path(&dir)) { *g = disk; }
    f(&mut g);
    if let Ok(t) = serde_json::to_string_pretty(&*g) { let _ = write_atomic(&dir, &t); }
}

#[cfg(test)]
mod file_tests {
    use super::*;
    fn tmpdir(n: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("meowly-set-{n}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d); std::fs::create_dir_all(&d).unwrap(); d
    }
    fn sample(name: &str) -> String { serde_json::to_string_pretty(&{ let mut s = Settings::default(); s.cat_name = Some(name.into()); s }).unwrap() }

    #[test]
    fn empty_file_falls_back_to_bak_and_not_overwritten() {
        let d = tmpdir("empty");
        write_atomic(&d, &sample("A")).unwrap();
        write_atomic(&d, &sample("B")).unwrap(); // .bak = A
        std::fs::write(main_path(&d), "").unwrap();
        let s = load_dir(&d).expect("bak'tan açılmalı");
        assert_eq!(s.cat_name.as_deref(), Some("A"));
        // yedek hâlâ yerinde; boş ana dosya yedeği ezmemeli
        write_atomic(&d, &sample("C")).unwrap();
        assert_eq!(read_valid(&bak_path(&d)).unwrap().cat_name.as_deref(), Some("A"));
        assert_eq!(read_valid(&main_path(&d)).unwrap().cat_name.as_deref(), Some("C"));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn corrupt_json_is_kept_as_broken_and_bak_used() {
        let d = tmpdir("corrupt");
        write_atomic(&d, &sample("A")).unwrap();
        write_atomic(&d, &sample("B")).unwrap();
        std::fs::write(main_path(&d), "{ \"cat_name\": \"X").unwrap();
        let s = load_dir(&d).expect("bak'tan açılmalı");
        assert_eq!(s.cat_name.as_deref(), Some("A"));
        let broken = std::fs::read_dir(&d).unwrap().flatten().any(|e| e.file_name().to_string_lossy().starts_with("settings.json.broken-"));
        assert!(broken, "bozuk dosya saklanmalı");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn no_file_no_bak_gives_none_and_keeps_broken() {
        let d = tmpdir("none");
        assert!(load_dir(&d).is_none());
        std::fs::write(main_path(&d), "garbage").unwrap();
        assert!(load_dir(&d).is_none());
        assert!(std::fs::read_dir(&d).unwrap().flatten().any(|e| e.file_name().to_string_lossy().starts_with("settings.json.broken-")));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn failed_commit_leaves_main_intact() {
        let d = tmpdir("fail");
        write_atomic(&d, &sample("A")).unwrap();
        // Yazma ortasında çökme: geçici dosya yazıldı ama yerine konmadı.
        std::fs::write(d.join("settings.json.99.0.tmp"), "{ yarım").unwrap();
        assert_eq!(load_dir(&d).unwrap().cat_name.as_deref(), Some("A"));
        // commit başarısız (hedef bir klasör): hata döner, geçici dosya temizlenir, ana dosya değişmez
        let d2 = tmpdir("fail2");
        std::fs::create_dir(main_path(&d2)).unwrap();
        assert!(write_atomic(&d2, &sample("Z")).is_err());
        assert!(!std::fs::read_dir(&d2).unwrap().flatten().any(|e| e.file_name().to_string_lossy().ends_with(".tmp")));
        let _ = std::fs::remove_dir_all(&d); let _ = std::fs::remove_dir_all(&d2);
    }

    #[test]
    fn empty_text_is_refused() {
        let d = tmpdir("emptytext");
        write_atomic(&d, &sample("A")).unwrap();
        assert!(write_atomic(&d, "").is_err());
        assert_eq!(load_dir(&d).unwrap().cat_name.as_deref(), Some("A"));
        let _ = std::fs::remove_dir_all(&d);
    }

    /// İki süreç gibi eşzamanlı yazanlar (iş parçacıkları): dosya her an geçerli bir JSON olmalı.
    #[test]
    fn concurrent_writers_never_leave_empty_file() {
        let d = tmpdir("conc");
        write_atomic(&d, &sample("0")).unwrap();
        let hs: Vec<_> = (0..4).map(|i| { let d = d.clone(); std::thread::spawn(move || for k in 0..60 { let _ = write_atomic(&d, &sample(&format!("{i}-{k}"))); }) }).collect();
        let d2 = d.clone();
        let reader = std::thread::spawn(move || { for _ in 0..400 { if let Ok(t) = std::fs::read_to_string(main_path(&d2)) { assert!(parse(&t).is_some(), "yarım/boş dosya görüldü: {t:?}"); } } });
        for h in hs { h.join().unwrap(); }
        reader.join().unwrap();
        assert!(read_valid(&main_path(&d)).is_some());
        let _ = std::fs::remove_dir_all(&d);
    }
}
