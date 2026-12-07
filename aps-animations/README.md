# aps-animations

Animated scenes of APS procedures, composed on [`svgoat`](https://github.com/LucaCappelletti94/svgoat).

The crate holds the scenes, each composed in Rust from the standard animations of `svgoat` and from the animations of the crate, which `register` adds to a registry. A scene takes its drawings from the registry it is given, since the drawings are rows of the database. The example reads them from the folder of the collection project.

```rust
use std::path::Path;

use aps_animations::scenes;
use svgoat::{Registry, Scene, SvgAsset, Theme, ThemeSpec};

let collection = Path::new(env!("CARGO_MANIFEST_DIR")).join("../plans/animations/collection");
let mut registry = Registry::standard();
aps_animations::register(&mut registry);
for entry in std::fs::read_dir(collection.join("assets"))? {
    let path = entry?.path();
    let name = path.file_stem().and_then(|stem| stem.to_str()).ok_or("A drawing has a name.")?;
    let drawing = std::fs::read_to_string(&path)?;
    registry.register_asset(name.to_owned(), SvgAsset::parse(&drawing)?);
}
let theme: ThemeSpec = toml::from_str(&std::fs::read_to_string(collection.join("theme.toml"))?)?;

let scene = scenes::ecosystem_photo(&registry, &Theme::new(theme)?)?.output;
let photograph = &scene.timeline().tracks[scene.exit_instance_track("photograph").as_ref()];
assert_eq!(photograph.pose_at(2.4).scale_x, 0.0);
assert_eq!(photograph.pose_at(3.25).scale_x, 1.0);
# Ok::<(), Box<dyn std::error::Error>>(())
```
