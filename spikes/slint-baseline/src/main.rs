// UNVERIFIED: Slint Image::load_from_path signature and Slint 1.x API details.

slint::include_modules!();

fn main() {
    // 1. Determine latest Data Dragon version.
    let versions: serde_json::Value = reqwest::blocking::get(
        "https://ddragon.leagueoflegends.com/api/versions.json",
    )
    .expect("versions fetch")
    .json()
    .expect("versions json");
    let version = versions[0].as_str().expect("version string");

    // 2. Cache directory.
    let cache_dir = dirs_cache(version);
    std::fs::create_dir_all(&cache_dir).expect("cache dir");

    // 3. Fetch champion list.
    let champ_url = format!(
        "https://ddragon.leagueoflegends.com/cdn/{}/data/en_US/champion.json",
        version
    );
    let champ_json: serde_json::Value = reqwest::blocking::get(&champ_url)
        .expect("champion fetch")
        .json()
        .expect("champion json");
    let data = champ_json["data"].as_object().expect("data object");

    // 4. Download icons (if missing) and decode each once.
    let mut champions: Vec<Champion> = Vec::with_capacity(data.len());
    for (id, _) in data {
        let icon_path = cache_dir.join(format!("{}.png", id));
        if !icon_path.exists() {
            let icon_url = format!(
                "https://ddragon.leagueoflegends.com/cdn/{}/img/champion/{}.png",
                version, id
            );
            let bytes = reqwest::blocking::get(&icon_url)
                .expect("icon fetch")
                .bytes()
                .expect("icon bytes");
            std::fs::write(&icon_path, &bytes).expect("icon write");
        }
        // UNVERIFIED: exact Slint API for loading an image from disk.
        let img = slint::Image::load_from_path(&icon_path).expect("image load");
        champions.push(Champion { icon: img });
    }

    let model = std::rc::Rc::new(slint::VecModel::from(champions));
    let ui = MainWindow::new().expect("window");
    ui.set_champions(slint::ModelRc::from(model));
    ui.run().expect("run");
}

fn dirs_cache(version: &str) -> std::path::PathBuf {
    // UNVERIFIED: LOCALAPPDATA availability; fallback to current dir.
    let base = std::env::var("LOCALAPPDATA").unwrap_or_else(|_| ".".to_string());
    std::path::PathBuf::from(base)
        .join("ligero-spike")
        .join("cache")
        .join(version)
        .join("champion")
}
