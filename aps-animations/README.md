# aps-animations

Animated scenes of APS procedures, composed on [`svgoat`](https://github.com/LucaCappelletti94/svgoat).

The crate holds motions that state the poses of their targets outright, and the scenes that call them. A scene takes its drawings from the registry it is given, since the drawings are rows of the database.

```rust
use core::time::Duration;
use std::collections::BTreeMap;

use aps_animations::motions;
use svgoat::theme::{Role, ThemeSpec};
use svgoat::{Params, Rect, Registry, Scene, SceneBuilder, SvgAsset, Theme};

let disc = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="-10 -10 20 20">
  <circle cx="0" cy="0" r="10" fill="role:ink"/>
  <circle id="anchor-origin" cx="0" cy="0" r="1"/>
</svg>"#;
let mut registry = Registry::standard();
registry.register_asset("disc", SvgAsset::parse(disc)?);
motions::register(&mut registry);

let roles = [("ink", "#0F172B"), ("paper", "#FFFFFF")]
    .into_iter()
    .map(|(name, color)| Ok((name.to_owned(), Role { color: color.parse()?, pattern: None })))
    .collect::<Result<BTreeMap<_, _>, Box<dyn std::error::Error>>>()?;
let theme = Theme::new(ThemeSpec { min_delta_e: 8.0, roles })?;

let frame = Rect::new(0.0, 0.0, 240.0, 240.0);
let scene = SceneBuilder::new("pop", frame, Duration::from_secs(2), &registry, &theme)
    .instance("disc", "disc", [120.0, 120.0])
    .step("pop", &["disc"], 0.5, 0.82, Params::new())
    .build()?
    .output;
let disc = &scene.timeline().tracks[scene.exit_instance_track("disc").as_ref()];
assert_eq!(disc.pose_at(0.5).scale_x, 0.0);
assert_eq!(disc.pose_at(1.0).scale_x, 1.0);
# Ok::<(), Box<dyn std::error::Error>>(())
```
