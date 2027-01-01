# aps-animations

Animated scenes of APS procedures, composed on [`svgoat`](https://github.com/LucaCappelletti94/svgoat).

The crate holds the scenes, each composed in Rust from the standard animations of `svgoat` and from the animations of the crate, which `register` adds to a registry. The drawings of the assets are rows of the database, so a scene takes them from the registry it is given. The drawings that stand for no asset, such as the check, are in `assets`, and `register` adds them too. It names each asset of the procedure by a key, such as `container`, and the cast it is given says which drawing fills the key. A sample is data too, its drawings say in which colours it is ground and extracted and of which material it is, and the registry holds the materials. The scenes of the lab open where the one before leaves the balls and the powder, which `Poses::played` computes once for each sample. `Poses::inputs` is the digest they are kept under, and it changes with everything they depend on. The example reads all of them from the folder of the collection project.

```rust
use std::{collections::BTreeMap, path::Path};

use aps_animations::scenes::{self, Poses, Stage};
use svgoat::{Cast, Material, Registry, Scene, SvgAsset, Theme, ThemeSpec};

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

let theme = Theme::new(theme)?;
let materials: BTreeMap<String, Material> =
    toml::from_str(&std::fs::read_to_string(collection.join("materials.toml"))?)?;
for (name, material) in materials {
    registry.register_material(name, material);
}
let cast: Cast = toml::from_str(&std::fs::read_to_string(collection.join("cast.toml"))?)?;

let poses: Poses = toml::from_str(&std::fs::read_to_string(collection.join("poses/plant.toml"))?)?;

let stage = Stage { registry: &registry, theme: &theme, cast: &cast, poses: &poses };
let scene = scenes::ecosystem_photo(stage)?.output;
let photograph = &scene.timeline().tracks[scene.exit_instance_track("photograph").as_ref()];
assert_eq!(photograph.pose_at(2.4).scale_x, 0.0);
assert_eq!(photograph.pose_at(3.25).scale_x, 1.0);
# Ok::<(), Box<dyn std::error::Error>>(())
```
