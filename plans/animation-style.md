# Animation style

One look and one way of moving for every APS procedure animation, written as rules a check can enforce. Working name "ink silhouette".

Status. Form, frame, technique, motion feel and the token of `accent` are settled with Luca. Rules marked "proposed" and the section "Open questions" await his answer in round 4.

## Reference

Three clips Luca made with Midjourney (still image, then image to video). Each is 624 × 624, 24 fps, 5.04 s. Copies and contact sheets live in `plans/animations/style/reference/`.

| Clip | Content |
| --- | --- |
| `elephant-jumps-out-of-jar.mp4` | the lid lifts, the elephant jumps out, dances, returns, the lid closes |
| `elegant-smooth-tap.mp4` | a mascot tap dances in place |
| `elephant-at-door.mp4` | an elephant leans out of a door frame, raises its trunk, returns |

Measured on the frames.

| Property | Value |
| --- | --- |
| tones | two, paper `#F5F4F7` to `#FFFFFF`, ink `#020202` to `#161611` |
| grey pixels | under 1 % of the frame, all on edges |
| ink coverage | 9 to 20 % of the frame |
| subject box | longer side 46 to 68 % of the frame side, centred |
| container stroke (jar wall, door frame) | 3.0 to 3.5 % of the frame side |
| cut line inside a mass | 0.8 to 1.6 % of the frame side |
| first frame against last frame | under 0.2 % of pixels differ |
| rest at the start | 0.2 to 0.4 s |
| rest at the end | 0.7 to 1.0 s |
| rhythm | actions of 0.15 to 1.5 s separated by rests |

## Roles

A scene carries no colour of its own. Each role reads a token of `style/theme.css` (decision D3 of `plans/collection-animations.md`), so the dark scheme and any retheming reach the animations.

| Role | Token | Use |
| --- | --- | --- |
| `ink` | `--color-text` | every mass, shell and light stroke |
| `paper` | `--color-surface` | the frame, cuts, the outline around a mass in front |
| `accent` | `--color-accent` | a made thing the step acts on (coffee filter open and folded, pin) |
| `sample` | proposed, `--color-role-produced` | collected plant material that is green or has no famous colour (leaf, stem, root, sapling) |
| `bloom` | new token `--color-bloom`, `oklch(80% 0.17 88)` light and `oklch(87% 0.17 95)` dark | the head of a flower that is collected or photographed, the yellow bands of the monarch caterpillar, the eggs of the ladybird |
| `berry` | new token `--color-berry`, `oklch(45% 0.21 2)` light and `oklch(74% 0.17 358)` dark | collected berries |
| `bark` | new token `--color-bark`, `oklch(58% 0.11 62)` light and `oklch(72% 0.11 68)` dark | a collected strip of bark, the wing cases of a caught insect and what the lab grinds and extracts of it |
| `record` | new token `--color-record`, `oklch(67% 0.21 18)` light and `oklch(60% 0.2 18)` dark | the mark that a recording runs, and nothing else |
| `second` | new token `--color-second`, `oklch(50% 0.22 293)` light and `oklch(60% 0.22 293)` dark | a made thing that meets an `accent` thing in one scene (tube with its cap and label) |
| `third` | new token `--color-third`, `oklch(48% 0.09 215)` light and `oklch(58% 0.09 215)` dark | a made thing that meets an `accent` thing and a `second` thing (extract vial with its cap, its strap and its code) |

Luca decided that `bloom`, `berry` and `bark` get tokens of their own and approved their values. Until `style/theme.css` defines one of them, `style_sheet.py` reads it from `PENDING_TOKENS`. The berry stays a pink red, because Luca reads an orange red as blood. The light berry is as dark as 45 % because a scene of svgoat holds it as a role beside the green `sample`, and its theme asks for a CIEDE2000 distance of 8 between any two roles under every simulated vision. At 45 % a deuteranope sees the two 14.0 apart, and the nearest role under any vision is `ink` at 13.0 for a protanope.

`second` has a token of its own too, a violet of the hue of `--color-role-intermediate` and darker than `accent`, which Luca chose on a still, `plans/animations/style/options/tube-tones.png`. The colour-blind check of the engine refuses `--color-role-intermediate` beside `accent`, since both have one lightness and a red-green blind eye sees two blues. The measures and the alternatives stand under "Colour-blind check" in `plans/collection-animations.md`. The name of the token is mine and waits for Luca's word.

`third` is a teal that Luca chose for the extract vial on 2026-12-12, on `plans/animations/style/options/vial-tones.png` and `vial-tones-deuteranopia.png`. A deuteranope sees it as a slate grey, apart from the blue `accent` and from the violet `second`. Luca approved its dark value and its name on 2026-12-12.

## Frame

The frame is a square 240 units on a side. A scene is clipped to its frame, and a host box of another ratio shows paper margins around the square. Things that enter a scene wait outside the frame.

## Form

| # | Rule |
| --- | --- |
| F1 | Two tones, `ink` and `paper`, and the subject colours of F14. No grey, gradient, shadow, texture or partial opacity in a rest pose. |
| F2 | A solid thing is an ink mass. |
| F3 | Detail inside a mass is a paper cut of one width. Cuts are few, and each one separates two parts or names the thing (midrib, cap ridges, crimped seam, the slot of a scalpel blade, the flute of a gouge). A part too small to carry the cut takes the fine cut, shorter as well as thinner (the midrib of a sapling leaf). |
| F4 | A thin see-through container is one ink stroke with paper inside, so its content shows (tube, viewfinder, the card of a photograph). |
| F5 | An insulated container is a thick ink wall around a paper cavity, closed by a plug that lifts off (box with its lid, dewar with its cap). The dewar is drawn closed wherever a scene does not put something into it, and its lifted cap shows a short plug, since Luca read a cap on a long plug as a mushroom. |
| F6 | A wrap is two ink layers, and its content shows only where it sticks out (open coffee filter). A closed wrap shows nothing of its content (folded filter). |
| F7 | A mass in front of another carries a paper outline one cut wide. |
| F8 | Bodiless things are light strokes (ripples, snowflakes, scan line, fog). |
| F9 | Caps and joins are round. Every corner of a made thing is rounded, outer and inner, the squares of a code and the posts of a rack included. A filled shape turns on a radius of 4 units and a line of the shell width on a radius of 8, and a side too short for the radius takes a smaller curve. A tip is sharp only where the thing is sharp (blade, scissors, tweezers, gouge, leaf tip). The pieces of the sample, the glints, the snowflake, the check, the brackets and the numerals keep their corners. |
| F10 | Made things are built from lines and arcs. Living things curve and taper freely. |
| F11 | No text, numerals or scales. A code is a glyph of three finder squares. The exceptions are the vessel of a cryogenic liquid, which carries the symbol of its content (N₂, Ar) in paper on its body, the freezer, whose display reads its temperature (−70°) in paper, and the freeze dryer, whose display reads its temperature above the time it counts up to its duration (−70°, 0h to 24h) in paper, the vial box and the vial holder, which carry the letters of their rows and the numerals of their columns in paper, and an ion, which carries the plus or the minus of its charge in paper. The symbol comes from the coolant and each reading is the value the app gives for the step that uses the instrument, cut sign by sign. |
| F12 | A frame holds the things its step acts on or with, and at most one indicator. No ground line, horizon or background. |
| F13 | The app is the camera. Viewfinder brackets stand for photographing and scanning, and no phone is drawn. |
| F14 | Every thing a step acts on is a subject and carries a colour, so a scene may show several colours. Everything else is ink, tools included. A thing keeps one colour in every scene. Collected plant material takes its natural colour where that colour is famous (a yellow flower head, pink red berries, a brown strip of bark) and `sample` green otherwise (leaf, stem, root), so one piece can hold two colours. Proposed for made things. A made thing takes `accent`, `second` or `third`, fixed per drawing so that two subjects of one scene differ, and the colour covers the thing and what is attached to it (cap, label) and stops at its content. |
| F15 | A cold thing is surrounded by falling snowflakes (section "Cold cue"). |
| F16 | Proposed. Line weights are constants of the frame. A drawing placed at another size keeps the stroke, light stroke, cut and outline widths. The exceptions Luca chose are the picture inside a photograph and the packed box that goes into the freezer, each a drawing shrunk with its strokes, and the Falcon tube, the grinding vial and the steel balls, whose lines follow the size they are shown at under their scale and under the camera. |

Every drawing is constructed from the constants. Living things may later be redrawn from Midjourney models. No hand is drawn until such a model exists, and no scene of the basic template needs one.

Constants, in frame units.

| Constant | Value | Share of the side |
| --- | --- | --- |
| stroke | 8 | 3.3 % |
| light stroke | 4 | 1.7 % |
| cut and outline | 2.5 | 1.0 % |
| fine cut | 1.5 | 0.6 % |
| smallest ink or paper feature | 2.5 | 1.0 % |
| subject box, longer side | 110 to 165 | 46 to 68 % |
| ink coverage | | 8 to 20 % of the frame |

Colours drawn so far.

| Thing | Colour as a subject |
| --- | --- |
| collected leaf, root, sapling, and the stem or stalk of any collected piece | `sample` |
| head of a collected or photographed flower, yellow bands of the monarch caterpillar, ladybird eggs | `bloom` |
| collected berries | `berry` |
| collected strip of bark | `bark` |
| wing cases of a caught insect, its powder and its extract | `bark` |
| coffee filter, open and folded | `accent` |
| tube with its cap and label | `second` |
| scissors, scalpel, gouge | ink |
| polystyrene box with its lid and code plate | `accent` |
| dry ice | ink |
| upright freezer with its door and display | ink |
| wash bottle, sheet of paper that wipes a blade, drop of ethanol on a blade | ink |
| ethanol in a vessel (bottle and cylinder of the dispenser, grinding vial) | `accent` |
| pin, dewar | none assigned |

## Icon weights

An icon is drawn on a grid of 24 units and shown at 24 px, where the frame constants would give a stroke of 0.8 px. It keeps the form rules and takes weights of its own. Luca approved the weights, the eighteen kind icons and the generic asset model drawing.

| Constant | Value | Share of the side |
| --- | --- | --- |
| stroke | 2 | 8.3 % |
| light stroke | 1.25 | 5.2 % |
| cut and outline | 0.75 | 3.1 % |
| clear margin inside the grid | 1.5 | 6.3 % |
| corner radius of a filled shape | 1 | 4.2 % |
| corner radius of a stroke | 2 | 8.3 % |

A kind icon names the action of a procedure template kind and carries a sign of action (an arrow, a motion mark, a stream, a drop), so that it never reads as the drawing of an asset. A see-through vessel is an outline with its content showing, as in the frame. `kind_icons.py` holds one icon per typed template table, the generic `procedure_templates` kind included, and `asset_model()`, the frame drawing of an asset model that has none of its own.

The corners of an icon are rounded by F9 at the two radii of the table, the arrowheads, the pin and the box of Packaging included. An arrowhead is drawn 1.15 times larger about its middle, so that its rounded corners reach about as far as its outline. The drops, the fragments of Ball milling, the exposure burst and the viewfinder brackets keep their corners and carry the class `free`. The blade of the scythe keeps its point and carries the class `pointed`. `kind_icons.py`, run with a folder, writes its previews there and the eighteen icons of the product into `icons/kinds`.

| Kind | Icon |
| --- | --- |
| Procedure | clipboard with two ticked lines |
| Aliquoting | dropper letting a drop fall into the first of three tubes |
| Ball milling | vial holding two beads and three fragments, shake marks on both sides |
| Centrifuging | rotor seen from above inside a rotation arrow |
| Container sealing | the ridged cap coming down onto a tube, with a down arrow |
| Disposal | waste basket with a lattice, a thing falling in |
| Fractioning | column of three different bands, each leaving sideways |
| Freeze-drying | snowflake under a water drop that leaves upwards |
| Freezing | snowflake beside a falling arrow |
| Geopositioning | pin over two rings |
| Harvesting | scythe with its two grips and a sweep mark |
| Packaging | open box with an arrow going in |
| Photographing | viewfinder brackets around a flash |
| Pouring | tilted jerry can with a stream and a drop |
| Retrieval | cabinet open to the right, arrow pointing right out of it |
| Storage | cabinet open to the left, arrow pointing right into it |
| Supernatant collection | outlined tube with a pellet at the bottom, a liquid level and a bulb pipette, with an up arrow |
| Weighing | balance with a tilted beam and two hanging pans |

Two constraints come from Luca's review. No icon may read as an org chart, which is how he read a tree of lines joining boxes. Container sealing uses the cap drawing, although the same card may show the cap as an asset.

The generic asset model drawing is a rounded block with a tag that carries a code.

## Composition

The app composes a scene from the template and from what the performer records, for instance the collected part, the tool in the slot and the coolant. A drawing therefore carries what any scene needs to place it. The collected part comes from the asset model of the sample. Each part is an asset model that names the drawing `plant` and one of its parts.

| # | Rule |
| --- | --- |
| S1 | A living thing is one drawing of named parts. The plant has `leaf`, `flower`, `fruit` and `root`. The tree has `bark`. |
| S2 | A part that can be collected has a cut, a point on its stalk. The piece is the part beyond the cut. It leaves whole, and the plant keeps a clean stump. |
| S3 | The collected part carries its colour from the first frame, so a scene shows what is taken before the tool arrives. |
| S4 | The plant has two states. `planted` stands in its mound and hides the roots. `lifted` shows the roots and no mound, and a scene uses it only when the roots have to be seen. The roots of a lifted plant hang straight down whatever the stem does, and a round joint closes the crown where stem and roots meet. They swing about the foot as one loose bundle when the plant is moved or cut, and settle hanging straight down. |
| S5 | A cutting tool is one rigid drawing with a bite point. A scene puts the bite on the cut, at the heading its staging names. Scissors bite at 0.8 of the blade from the pivot and close. A scalpel bites 12 units behind its tip and draws back along its own line. A gouge bites with the edge of its blade, held 45° off the trunk with its bevel on the bark, and cuts down the flank. |
| S6 | Proposed. A staging places one part for its cut. It names where the plant stands, how far the stem leans, the heading of the tool, the room the tool finds past the cut and how the piece lies in the filter. A staging whose plant is carried into place also names where the foot of the upright plant rests when the scene opens. The filter waits at one place and catches at one mark for every part, and a staging may lower both by a distance it names. The filter is carried to the same end place in every cut. |
| S7 | Proposed. The piece falls between the two layers of the filter. The filter stands behind the plant when the part hangs over it, and before the plant otherwise. |
| S8 | The fruit is a cluster of berries that hangs from a stalk arching high out of the stem, where the right leaf otherwise grows. Every berry hangs on a pedicel of its own. The plant shows the cluster only when the fruit is collected, and the cut sits just past the top of the arch. |
| S9 | A plant too small to cut is a drawing of its own, `sapling`, collected whole with its roots and with no tool. It lifts out of its mound unaided and drops into the filter. |
| S10 | A code plate is drawn on a thing only where the template expects that thing to be scanned. Every drawing that can carry one takes it as an option (`coded`). Each thing has a code of its own, the same on every drawing of it, and no two things share one (`CODE_BEARERS`). |
| S11 | The tree is a drawing of its own with one part, `bark`, a strip on the flank of the trunk that faces the filter. Its cut is the upper end of the strip. The strip lies inside the silhouette of the trunk, so it carries the paper outline of F7 wherever it carries a colour, and the trunk keeps a scar where the strip grew. A strip that grows is drawn in front of the gouge that lifts it, on the sheet and in motion. |

Stagings.

| Part | Plant | Tool heading | Room past the cut | Filter | Piece at rest |
| --- | --- | --- | --- | --- | --- |
| `leaf` | upright | 40° down to the left | 12 units, as far as a scalpel reaches past the cut when it bites, 5.0 units short of the stem | behind the plant, under the leaf | tip inside, stalk out of the mouth |
| `flower` | the stem bends 26° over the filter | 10° down to the left | open | before the plant | head in the mouth, stem inside |
| `fruit` | upright, the cluster hangs over the mouth of the filter | 20° down to the left | 12 units, as far as a scalpel reaches past the cut when it bites, up to the rising side of the arch | behind the plant, under the cluster. It waits and catches 15 units below its mark | cluster inside, stalk and top berries at the mouth |
| `root` | lifted for the whole scene. It opens upright at the left, its foot at `(57, 135)`, and is carried until the stem is held back 60° and the roots hang over the mark of the filter | 30° down to the left | proposed, 13.4 units, as far as the foot of the plant | behind the plant, slides under the roots once the plant is in place | tip inside, cut end out of the mouth |
| `bark` | the tree stands upright at the left, its flank towards the filter | 45° down to the left, the bevel on the flank | 3.5 units down the flank, short of the flare of the trunk | behind the tree, beside the trunk | strip inside, one end at the mouth |
| `sapling` | no cut, the whole plant travels | none | no cut | beside the sapling | roots inside, leaves out of the mouth |

The sheet row "The cut composed from the collected part and the tool in the slot" shows the bite of `leaf`, `flower`, `fruit` and `root`, each with scissors and with a scalpel, and the bite of `bark` with the gouge.

An upright lifted plant stands 164 units tall at the scale of the cut scenes, and the mouth of the filter sits 130 units below the top edge of the frame. Holding the stem back is what keeps the flower, the roots and the filter inside one frame.

Luca decided how the root cut opens. The plant rests upright at the left of the frame with its green root showing, and is then carried into the pose of the cut, as if moved there. The filter cannot sit at its mark meanwhile. An upright plant lifted until its roots clear the rim has its flower about 30 units outside the top edge, and a plant turned back first has to move right while its roots are still level with the filter. A search over every place of the foot in steps of 3 units and every turn of the stem in steps of 3° finds no carry that stays inside the frame and clear of a filter at its mark. So the filter opens at its waiting place, as in the other cuts, and slides under the roots once the plant is in place, which makes the scene 5.6 s long.

Luca passed over three alternatives.

| Alternative | What it gives up |
| --- | --- |
| the filter slides under while the blade arrives, in a scene of 5.0 s | two things move at once, against M6 |
| the plant enters from outside the frame already held back 60°, the filter at its mark | the upright rest, and a first frame that shows the plant |
| the filter stays at its mark and the roots pass in front of it | the roots need a paper outline under F7, and the plant reads as passing through the filter that catches its root |

Bark is collected from a drawing of its own, `tree`, since Luca asked for an actual tree. Luca decided that a gouge pushed by hand takes it. The gouge lifts a strip of bark and stops where the wood resists. A protocol that samples the bark of living lianas for GC-MS works this way, with a woodworking gouge that lifts a strip of 1 × 3 cm, 2 to 3 mm thick, and all ten plants were healthy two years later ([Paez et al. 2026](https://www.frontiersin.org/journals/analytical-science/articles/10.3389/frans.2026.2014551/full)). It is one tool, which is what the tool slot of the template and the pairing photo expect, and a blade of that kind is sterilised in ethanol between samples ([Barrett et al. 2026](https://pmc.ncbi.nlm.nih.gov/articles/PMC12964807)).

Luca passed over four other tools.

| Tool | Piece | Source | What it gives up |
| --- | --- | --- | --- |
| chisel and hammer | a square of 1 cm, cut down to the wood | [Novaes et al. 2009](https://www.geneticsmr.org/articles/an-efficient-protocol-for-tissue-sampling-and-dna-isolation-from-the-stem-bark-of-leguminosae-trees.pdf) | a scene and a template with one tool |
| cork borer of 5 mm | a round plug of outer bark and phloem | [Zhao et al. 2011](https://journals.plos.org/plosone/article?id=10.1371%2Fjournal.pone.0026649) | a silhouette that a collector knows at a glance |
| punch of 3 cm and mallet | a disc of bark and cambium | [Schmitz et al. 2019](https://research.fs.usda.gov/download/treesearch/59118.pdf) | one tool, and a small wound (7 cm² against 3 cm²) |
| scalpel | a small strip | none found | a protocol to follow |

Luca approved the tree, the gouge and the four key poses of the bark cut. The tree stands 164 units tall on a trunk 21 to 25 units wide, with one bough under its crown. The strip is a scoop 34 units long and 8 deep, 28.9 by 6.8 units in the cut scene. Key pose 2 sets the edge of the gouge on the upper end of the strip, the strip in front. The bark tile of the slot row repeats it. Key pose 3 draws the gouge 16 units back from the lower end of the scar, since its stroke has taken it down the flank by the time the strip drops.

Luca decided that the gouge is held 45° off the trunk, where it clears the crown by 11 units, and that its stroke runs down the flank with the bevel riding the wood. A carver holds a gouge 15° to 20° off the wood with the bevel rubbing ([Pye 2017](https://woodcarvingillustrated.com/tuning-your-tools/)), and a hold closer than about 40° to the trunk runs the handle into the crown.

Luca passed over two ways to a hold of 20°.

| Alternative | What it gives up |
| --- | --- |
| a close-up of the trunk, the crown outside the frame | a frame that shows a whole tree |
| a tree with no crown above the flank that is cut | an upright, even tree |

Luca decided that the strip is brown, in the role `bark`, since F14 gives collected material its natural colour where that colour is famous. The paper outline of S11 keeps the strip next to paper, where its contrast is 4.41 in the light scheme and 7.96 in the dark one, above the 3:1 that [WCAG 2.2, 1.4.11](https://www.w3.org/TR/WCAG22/#non-text-contrast) asks of a graphical object against what it touches. Against the ink of the trunk it reaches 4.04 and 2.31, which is why the outline is needed. Luca passed over `sample` green, at 3.65 and 10.40 against paper, which the strip would share with a leaf.

A photograph is seen through the camera, whose frame is the frame of the scene. Luca chose it on seven clips, one per scene of a photograph. Three marks keep their places on the frame while the camera moves under them. The plant opens where the cut of a leaf shows it, larger, its box filling 212 units of the frame.

| Mark | Drawing |
| --- | --- |
| viewfinder | four brackets in the stroke, with arms of 18 units and the paper outline of F7, 14 units inside the corners of the frame. They come in from outside the corners and leave once the photograph rests |
| glint | the exposure burst of the Photographing icon, a star of four points with a radius of 14.3 units, with the paper outline of F7. It pops at (200, 40), inside the top right corner of the viewfinder |
| photograph | a card of one ink stroke with paper inside, its corners rounded at 6 units, with the paper outline of F7. It holds the subject as the viewfinder holds it, at 0.3 of the size of its drawing, 5 units inside the stroke. It falls from the glint to (192.7, 160.25), under the check, and stays until the scene fades |

The picture is the subject shrunk with its strokes, the one drawing that sets aside F16 and the smallest feature. Its stalk is 1.05 units thick at the least, and its midrib and its paper outlines 0.88. Luca chose it over a small plant drawn for that size by the rules, which asks one more drawing of every subject. The plant placed at that size with its strokes kept, as F16 proposes, hollows its leaves and was left off the sheet. `plans/collection-animations.md` lists the other candidates he passed over and the measures of the poses.

As the card falls the camera draws back from 2.45 s to 3.25 s (`GLIDE`) and leaves the subject at the left, the habitat at 0.78 of its size at the shot and the plant at 0.8, so the card covers none of it at rest. The lines of the subject grow and shrink with it, unlike a camera move between two scenes under M7.

The sheet rows of C5, C6, C7 and C8 show frames that `cargo xtask stills` draws from the Rust scenes at the instants `KEY_POSES` of `build_sheet.py` holds.

Luca approved the habitat of C5 Ecosystem photo on `options/habitat-combined.pdf`, a meadow under a tree with the plant to collect, a bee, a butterfly and a dragonfly. On his word it also holds two boletes, one with its cap spread and close beside it a smaller, chunky one with its cap closed, which leans 25° to the right, low weeds on the right of the plant and a woodpecker with a long beak on the left side of the trunk, so that its animals are more than insects, and its insects are drawn at 0.5 of the size on that sheet. A subject of a photograph that is a scene of its own is drawn for the box the viewfinder closes on around the plant, so the three marks keep their places. Everything in it stands against paper on one mound, with every foot sunk into it. The plant inside it is drawn for its size by the rules, 0.43 of the plant drawing, with stems as thick as the smallest feature and leaves too narrow for a midrib, and the colour of its leaf is left to each scene. The top right of the box stays clear for the glint, which at its largest keeps 15.32 units from the nearest insect.

A habitat lives all through its scene, and only its picture in the photograph is still. The wind leans the plant, the bough and crown of the tree and every tuft of grass, each as far and as late as it gives. A bee and a butterfly fly a wave and every pair of wings beats. A habitat also shows what its ecosystem does. In C5 a woodpecker pecks the trunk in bursts, the bee flies to the flower and feeds on it, and a dragonfly flies one straight lane, behind the tree, takes the butterfly and carries it out of the frame. The shot falls just before it reaches it, so the photograph keeps the bee on the flower and the instant before the catch. `plans/collection-animations.md` gives the tracks and their measures.

The insects are the second drawing that sets aside the smallest feature, on Luca's word. As drawn their antennae are 1.2 units thick, and the egg-shaped body of the butterfly lies inside a rim of paper 1 unit wide. At 2.5 units, the smallest feature and the outline of F7, he found both too heavy for bodies about 20 units long. The habitat shrinks the insects with their strokes to 0.5 of their drawings, also on his word, which leaves antennae of 0.6 units, a rim of 0.5 and stripes of 1.25 on the bee. The line of paper between the two boletes, 1.25 units wide, is the third such feature. The woodpecker, 27.25 units tall, is the fourth, with a beak that ends in a point, a foot 2.25 units thick, a tail 1.75 units wide at its tip and an eye 1.8 units across. `plans/collection-animations.md` lists the candidates he passed over and the measures of the poses.

C8 Label photo keeps the plant in its scene, on Luca's word, since the plate alone lacks its context. The scene opens on the whole plant beside its plate, and the camera closes in on the plate from 0.25 s to 1.15 s (`GLIDE`) until the box around it, 5 units clear of it, fills 190 units of the frame. The stem, the leaf and the mound stay in view at the edges, cropped by the frame as a camera crops them. The plate then draws back to 0.9 of its size. The photograph holds the whole plate at 1.16 of its size. The plate stands in C6 and C8 only, and the photograph of C6 then holds the plant and the plate. Luca approved both scenes on the clips `plans/animations/collection/proof/label-photo.mp4` and `plans/animations/collection/proof/labelled-sample-photo.mp4`.

C7 Detail photo keeps the plant of the sample photo and closes the camera in on one feature as C8 does, which shows in its own colour. Luca chose four variants. The leaf to collect is green, in a box from (85.5, 100) to (135.5, 127.75). The flower shows its head in the `bloom` yellow, in a box from (46.15, 24.75) to (81.85, 60.45). Herbivory is a monarch caterpillar on the upper edge of the dark leaf, banded in black, yellow and white, with eight stub legs, two filaments at the head and one at the tail, and three bites ahead of its head, in a box from (17.25, 59.25) to (63.75, 88.5). Refuge is a clutch of seven ladybird eggs in the `bloom` yellow, smooth ovoids 6.6 units long and 4.2 wide that stand upright and touch each other on the underside of the dark leaf, in a box from (18.25, 79.75) to (53.75, 110.5). The eggs are drawn before the plant, so the leaf hides the end each is laid by. The leaf to collect stays green in every variant, since a thing keeps one colour in every scene. The camera closes in until the box and 5 units around it fill 176 units of the frame, and the feature draws back to 0.9, 0.8, 0.85 and 0.85 of its size at the shot. The photograph holds the feature at 0.86, 1.21, 0.93 and 1.22 of its size. Where a bracket, the glint or the card passes in front of the plant, its paper outline parts them. The drawings stand on `plans/animations/style/options/detail-photo-candidates.pdf`.

In the herbivory variant the caterpillar chomps three times before the shot, from 0.2 s, 0.65 s and 1.1 s. Each time its head nods 34° about the middle of the segment behind it in 0.12 s and comes back in 0.3 s, and a bite pops open as the head comes down, the nearest one first. The head moves as two layers, one under the body and one over it, so the segment behind it keeps its band while the head nods. The leaf, the flower and the eggs only sway with the plant, about its foot. In the dark scheme the ink and the paper of the caterpillar swap with the tones of the app theme, so its black bands show light and its white ones dark. Luca approved the four scenes on the clips `plans/animations/collection/proof/detail-photo-leaf.mp4`, `detail-photo-flower.mp4`, `detail-photo-herbivory.mp4` and `detail-photo-refuge.mp4`.

C12 Wrap shows the filter alone at 1.12 of its size, with the leaf where the cut left it. Luca chose the fold. A tap dips the filter 5 units and the leaf slides down between the two layers, its tip still at the mouth. The top turns down over a fold line 16 units below the corners of the mouth, and the band of 18 units under that line turns down again over a second line, the seal fold. The left side then folds over a line 26 units left of the middle, the right side over a line 26 units right of it, and the check pops. Every fold plays in two beats. The panel that folds closes onto its fold line in 0.2 s (`GRAVITY`), and its turned side opens from that line over what stays in 0.16 s (`ARRIVE`), 7 % past its place, and settles in 0.14 s. The folds start at 1.0 s, 1.6 s, 2.2 s and 2.8 s, the check pops at 3.5 s, and the scene fades at 4.32 s in a loop of 4.72 s. The leaf closes with the mouth and nothing of it shows afterwards (F6). The fold ends on the packet, a strip 52 units wide and 80 tall in the units of the filter, which shows the stepped edge of the doubled band and the diagonal edges of the two sides. The drawing `packet` is that strip, 51 units tall, as it stands in the cast and rests on the cone of the tube in the poses of C13. Luca approved the scene on the clip `plans/animations/collection/proof/leaf-wrap.mp4` and the packet on the sheet.

The sheet row "C12 Wrap, four key poses" shows the scene `leaf-wrap` at 0.2 s, 0.95 s, 2.15 s and 4.0 s, four frames that `cargo xtask stills` draws from the Rust scene at the instants `KEY_POSES` of `build_sheet.py` holds.

C13 Tube and scan opens on the packet upright above the mouth of the tube, which waits 58 units below its place and is cut by the bottom edge of the frame. Luca chose that move and approved the scene on its clip. After a rest of 0.5 s the packet tips 8° to the left, 6 units across and 5 up, in 0.25 s (`SWAY`), then falls 160 units into the tube in 0.5 s (`GRAVITY`) while it levels, and the camera travels down the 58 units with it in 0.6 s (`GLIDE`). The tube dips 3 units under the packet (0.08 s on `ARRIVE`, back in 0.32 s on `SWAY`). The cap swings in from the top right turned 14°, across on `GLIDE` and down on `ARRIVE` from 1.7 s to 2.1 s, hovers 18 units above the mouth, and comes down level in 0.2 s (`GRAVITY`), and the tube dips under it as it did under the packet. The scanner then reads the code. Four brackets of the heavy stroke with arms of 12 units grow at 2.9 s around a view of 116 by 46 units about the code plate, each from 3 units outside its corner. A line of the light stroke, 96 units long, pops above the code at 3.15 s, sweeps 34 units down over it from 3.5 s to 4.0 s (`GLIDE`) and goes, and the brackets go at 4.1 s. The check pops at (186, 44) at 4.4 s, the scene fades at 5.22 s and the loop lasts 5.62 s.

The sheet row "C13 Tube and scan, four key poses" shows the scene `tube-scan` at 0.75 s, 2.15 s, 3.75 s and 4.9 s, four frames that `cargo xtask stills` draws from the Rust scene at the instants `KEY_POSES` of `build_sheet.py` holds.

C14 Preserve holds one framing, the open box of dry ice at 1.2 of its drawing in `accent` with its grains of dry ice in ink, and the capped tube of C13 at 0.48 of its size upright above it, its middle at (120, 56.6). Luca chose the storyboard and approved the scene on its clip. After a rest of 0.5 s the scanner reads the code of the box. Four small brackets with arms of 9 units grow at 0.5 s around a view of 46.8 units square about the code plate, each from 3 units outside its corner. A line of the light stroke, 38.8 units long, pops above the code at 0.75 s, sweeps 32.8 units down over it from 1.1 s to 1.6 s (`GLIDE`) and goes, and the brackets go at 1.7 s. The tube then leans 6° to the left and lifts 5 units from 2.1 s to 2.3 s (`SWAY`), falls 105.8 units by 2.8 s (`GRAVITY`) while it turns over to lie with its cap to the right (`GLIDE`), rocks 6° past level in 0.1 s (`ARRIVE`) and settles by 3.1 s (`SWAY`). It lies on the grains of dry ice, which give way under it, in front of them and behind the code plate of the box. The box dips 2 units under it with everything it holds (0.08 s on `ARRIVE`, back in 0.32 s on `SWAY`). The lid swings in from the top right turned 12°, across on `GLIDE` and down on `ARRIVE` from 3.2 s to 3.6 s, hovers 36 units above the mouth, and comes down level from 3.7 s to 3.9 s (`GRAVITY`), and the box dips under it as it did under the tube. Three snowflakes of radius 14 then grow at (52, 62), (124, 54) and (210, 162), one every 0.15 s from 4.0 s, each in 0.5 s (`ARRIVE`), and each drifts about 10 units down while it turns about 28° in 1.15 s on two legs of `SWAY`. They are the three flakes that a static drawing of the cold cue shows, and none crosses the box or the check. The check pops at (214, 40) at 4.5 s, the scene fades at 5.5 s and the loop lasts 5.9 s.

The sheet row "C14 Preserve, four key poses" shows the scene `box-preserve` at 1.35 s, 2.6 s, 3.65 s and 5.0 s, four frames that `cargo xtask stills` draws from the Rust scene at the instants `KEY_POSES` of `build_sheet.py` holds.

Freeze holds one framing, the upright freezer in ink on the left and the packed box on its right. Luca chose the form, the tone, the reading and the content of the box on stills and approved the scene on its clip. The freezer is 124 units wide and 196 tall from (26, 22), with two shelves 100 units wide and 62 tall, a code plate of side 24 at (38, 186) beside a grille of three cuts, and a band of 26 units above the shelves on which the display reads `−70°` in paper, 14 units tall. Its door, 124 units wide and 126 tall with a grip, hangs on the left edge from 50 units down and stands open to the left, seen nearly edge on at 0.11 of its width. The box is the shut box of C14 at 0.5 of its drawing, 70 units wide, with no dry ice in it and the tube lying on its floor under the lid, and its middle waits at (196, 78.5). It is shrunk with its strokes, the second drawing that sets aside F16, and the parts of its tube are thinner than the smallest feature. After a rest of 0.5 s the scanner reads the code of the freezer. Four small brackets grow at 0.5 s around a view of 42 units square about the code plate, each with a paper outline. A bar as thick as the light stroke, 34 units long with a paper outline, pops above the code at 0.75 s, sweeps 28 units down over it from 1.1 s to 1.6 s (`GLIDE`) and goes, and the brackets go at 1.7 s. The outlines part the ink scanner from the ink freezer. The box then draws back 4 units and tilts 2° from 2.1 s to 2.3 s (`SWAY`), slides 112 units to the left by 2.85 s (`GLIDE`) tilted 2° the other way, and levels by 3.05 s (`SWAY`). It travels 4 units above its rest, comes down onto the upper shelf from 2.65 s to 2.85 s (`GRAVITY`), and rests with its middle at (88, 82.5). The door opens to 0.2 of its width from 3.1 s to 3.3 s (`SWAY`) and swings shut by 3.75 s (`GRAVITY`), its width passing through zero, the pose that shows it edge on. The freezer shifts 2 units to the right under it with the box and the door (0.08 s on `ARRIVE`, back in 0.32 s on `SWAY`). The shut door covers both shelves and stops under the band of the display, which keeps its 26 units, since a door that reaches into the band makes the reading look smaller, as Luca saw. Three snowflakes of radius 14 then grow at (192, 104), (216, 158) and (186, 204), one every 0.15 s from 4.0 s, with the growth and the drift of C14, and none crosses the freezer or the check. The check pops at (214, 40) at 4.5 s, the scene fades at 5.5 s and the loop lasts 5.9 s. Ink covers 22.7 % of the frame while the door is open and 43.1 % once it is shut, over the ink coverage of the frame, which Luca was told when he chose the ink freezer.

The sheet row "Freeze, four key poses" shows the scene `box-freeze` at 1.35 s, 2.6 s, 3.62 s and 5.0 s, four frames that `cargo xtask stills` draws from the Rust scene at the instants `KEY_POSES` of `build_sheet.py` holds.

Retrieve plays Freeze backwards in the framing of Freeze, with its freezer, its door and its box. Luca chose its ending on a still and approved the scene on its clip. The freezer stands shut over the box, and after a rest of 0.5 s the scanner reads its code with the brackets and the bar of Freeze at the same instants. The upper arms of the brackets stand against the lower edge of the shut door. The door swings open from 2.1 s to 2.55 s (`GLIDE`), its width passing through zero to 0.2 on the far side of its hinge, and settles at 0.11 by 2.75 s (`SWAY`). The freezer gives 2 units to the left as the door starts, with the box and the door (0.08 s on `ARRIVE`, back in 0.32 s on `SWAY`). The box then draws back 4 units, lifts 4 units off the shelf and tilts 2° from 2.8 s to 3.0 s (`SWAY`), slides 112 units to the right by 3.55 s (`GLIDE`) tilted 2° the other way, and levels by 3.75 s (`SWAY`) with its middle at (196, 78.5), where it waits at the start of Freeze. The door stays open and no snowflake falls. The check pops at (196, 138) at 4.0 s, under the box, since the box rests where the check of Freeze stands. The scene fades at 4.82 s and the loop lasts 5.22 s. Ink covers 39.2 % of the frame while the freezer is shut and 22.7 % once it is open.

The sheet row "Retrieve, four key poses" shows the scene `box-retrieve` at 1.35 s, 2.35 s, 3.3 s and 4.5 s, four frames that `cargo xtask stills` draws from the Rust scene at the instants `KEY_POSES` of `build_sheet.py` holds.

The sheet row "Tube out of the box, four key poses" draws the poses of the scene `tube-retrieve` of `plans/lab-animations.md` at 0.75 s, 1.7 s, 3.75 s and 4.9 s. The first two stand in the shot of the box. The last two stand in the frame the camera of the scene closes in on, the tube as `tube-scan` shows it.

The sheet row "Tube into the freeze dryer, four key poses" draws the poses of the scene `tube-dry` of `plans/lab-animations.md` at 1.35 s, 2.95 s, 4.1 s and 6.6 s. The second draws no chamber, since the chamber waits above the frame while the tube travels.

The sheet row "Tube out of the freeze dryer, four key poses" draws the poses of the scene `tube-dried` of `plans/lab-animations.md` at 0.8 s, 1.3 s, 3.75 s and 4.9 s. The first two stand in the shot of the freeze dryer. The last two stand in the frame the camera of the scene closes in on, the tube as `tube-scan` shows it.

The sheet row "Packet onto the balance, four key poses" draws the poses of the scene `packet-weigh` of `plans/lab-animations.md` at 1.1 s, 2.0 s, 3.4 s and 5.45 s. The first stands in the frame of the tube and the last two in the frame of the balance. The second stands where the camera is at that instant, between the two, with the balance at the left edge and the tube at the right.

Clean the blade holds one framing, the scalpel of the cut lying across the frame at 1.7 of its drawing, its blade to the left and its tip at (20, 172). Everything in it is ink. Luca chose the wash bottle and the tones on stills, asked on the clips for the sparkles and for the paper to be shown folding, and approved the scene on its clip. A sheet of paper 44 units square with its upper left corner turned down waits above the blade with its middle at (64, 114). The wash bottle, a body 40 units wide and 74 tall under a cap with a bent spout, comes in from the top right from 0.5 s to 0.85 s and tilts 18° to the left, the mouth of its spout at (72, 62). It is squeezed to 0.88 of its width at 0.95 s and at 1.35 s. Each squeeze lets a drop grow at the mouth in 0.1 s, fall 36 units by 0.3 s after the squeeze (`GRAVITY`) and sink into the sheet, which dips 2 units under it. The bottle leaves as it came from 1.75 s to 2.1 s. The sheet comes down from 2.0 s to 2.3 s (`GLIDE`) until its middle lies on the back of the blade at (80, 172), its lower half in front of the blade. Its upper half folds down onto that line from 2.35 s to 2.55 s (`GRAVITY`), the time a panel of the filter takes to close in C12, and leaves a paper 44 units wide and 22 tall with an outline of its own. The open sheet shows no line where it folds. The folded paper wipes 52 units to the left from 2.65 s to 3.0 s (`GLIDE`), hops back to the handle by 3.3 s, 30 units above the blade on the way, and wipes again by 3.65 s. The scalpel gives 2 units to the left under each wipe. The paper is then tossed, 6 units back and 12 up with a lean of 10° by 3.82 s (`SWAY`), and falls out of the frame by 4.25 s (`GRAVITY`), turned 150°. Three sparkles, four-pointed stars of radius 9, 6 and 5 at (52, 150), (80, 140) and (30, 198), pop one every 0.14 s from 3.95 s, and each shrinks to half its size and grows back once, half a second after it popped. They tell the clean blade from the flash of a photograph, which is one glint. The check pops at (214, 40) at 4.45 s, the scene fades at 5.45 s and the loop lasts 5.85 s. Ink covers 7.2 % of the frame at rest, 12.9 % with the bottle, 5.4 % while the folded paper lies on the blade and 6.1 % at the end, under the 8 % of the ink coverage of the frame whenever the bottle is out.

The sheet row "Clean the blade, four key poses" shows the scene `blade-clean` at 1.2 s, 2.85 s, 4.08 s and 5.1 s, four frames that `cargo xtask stills` draws from the Rust scene at the instants `KEY_POSES` of `build_sheet.py` holds.

The sheet row "C5 Ecosystem photo, four key poses" shows the scene `ecosystem-photo` at 0.6 s, 1.85 s, 2.85 s and 4.55 s, four frames that `cargo xtask stills` draws from the Rust scene at the instants `KEY_POSES` of `build_sheet.py` holds.

Recording for gaussian splatting is seen through the camera, whose frame is the frame of the scene. Luca chose it on a clip among two and approved the fern, the horsetail and the red of its mark one by one. The plant stands in the middle at 0.84 of its drawing, and the camera goes once round it from 1.2 s to 5.2 s. The leaves turn about the stem, six trees pass behind the plant, and six low plants, the fern, the grasses and the horsetail in turn, pass behind it and, larger and lower, before it, so that nothing hides the plant. Twelve marks round the red mark of the recording grow one by one as the camera films from their direction. The scene shows no number. Then what stands around the plant fades, the plant turns into 309 ellipses that turn once, and the check pops.

The sheet row "Recording for gaussian splatting, four key poses" shows the scene `splat-recording` at 1.7 s, 3.6 s, 5.85 s and 7.8 s, four frames that `cargo xtask stills` draws from the Rust scene at the instants `KEY_POSES` of `build_sheet.py` holds.

A video, of the site in `site-video` and of the sample in `sample-video`, is seen through the camera, whose frame is the frame of the scene. Luca approved the drawings of both and the clip each plays as. The brackets come in, a red mark pops and beats while the camera travels from 1.35 s to 4.25 s, and what the camera passes goes by at the speed of its depth, the clouds slowest and the grass and the dandelions before the camera fastest. What lies far, the clouds, the hills, the conifers and the broad tree, is drawn in line of 2.5 units with paper inside, and what lies near is solid ink. In the site the camera travels past the reeds, the horsetail, the fern, the hedgehog and the log to the tree and the plant. In the sample it makes a short way past the plant. The recording ends on a card of film with holes along its sides, in which the video plays again, where a photo ends on a card with a still picture. The scenes show no number.

The sheet rows "Video of the site, four key poses" and "Video of the sample, four key poses" show the scenes at 1.2 s, 2.8 s, 4.2 s and 6.6 s, four frames each that `cargo xtask stills` draws from the Rust scenes at the instants `KEY_POSES` of `build_sheet.py` holds.

Seeds have no single drawing, since each kind of seed bearer needs an approach of its own.

## Motion

| # | Rule |
| --- | --- |
| M1 | A scene opens and closes on a rest pose held at least 0.4 s. |
| M2 | Pose to pose. Actions are separated by short rests. |
| M3 | Every action has anticipation and follow-through (the scissors open wider and pull back before they close, the stem keeps swinging after the cut, the filter dips under the leaf it catches). |
| M4 | Travel follows an eased arc. Nothing moves in a straight line at constant speed. |
| M5 | Made things stay rigid and get life from timing, tilt, anticipation and overshoot. Living things move as rigid parts on springs (the stem leans about its foot) and sway a little at rest. |
| M6 | One action at a time. |
| M7 | The camera follows a thing that carries over from one scene into the next. It closes in or pulls back in about 0.7 s on `GLIDE`, every stroke keeps its width, and the closer shot holds nothing of the wider one cropped at an edge. Luca chose it on a clip of two held poses, `options/join-A-camera.mp4`. Inside a scene the camera travels with its subject at one size, as in C13, where it moves down with the packet that falls into the tube and settles a tenth of a second after it lands. |
| M8 | A scene lasts 4 to 6 s. |
| M9 | A scene that ends where it starts loops with no seam. A scene that ends elsewhere holds its end pose, fades to paper over 0.2 s and fades back in on its start pose over 0.2 s. |

Luca approved the motion on two proofs, clips of `plans/animations/style/`, the cut of a leaf with scissors (`cut-motion.mp4`) and the cut of a flower with a scalpel (`flower-cut-motion.mp4`). The timings of the first are the standard, and the second adds the beats of its own below.

The scenes of `aps-animations/src/scenes/cut.rs` play the cuts on the mechanics of `svgoat`, where a stem, a bundle of roots and a falling part answer by their weight and their stiffness. `plans/animations-on-svgoat.md` records each of those scenes and the clip Luca accepted it on. The beats and the measures of the cuts on a plant below are those of the proofs.

| Beat of the scalpel cut | Duration | Easing |
| --- | --- | --- |
| stem bends 26° over the filter | 0.55 s | `SWAY` |
| edge sets down on the stem | 0.2 s | `SWAY` |
| blade draws back through the cut, 26 units to the cut and 58 units on in one stroke | 0.29 s, 0.16 s | `GRAVITY`, `ARRIVE` |
| stem recoil from the bend | first swing 0.38 s, then as the leaf cut | `ARRIVE`, `SWAY` |

The stroke of the blade carries on past the cut so that the flower falls clear of the tool.

A third proof, the cut of a root with a scalpel on the lifted plant (`root-cut-motion.mp4`), is settled with Luca. A scalpel sets its edge up to 14 units past its bite. Where a staging leaves less room than that past the cut, the blade sets its edge as far as the room goes and hovers behind that pose by what the staging denies, so it slides in along its own line where it cannot be lowered. The foot of the plant lies 13.4 units past the cut of the root, and a blade set 14 units past its bite would lie across the crown and the middle root, ink on ink. Scissors reach 12.8 units past the cut when they bite, which the room of the root allows.

The same proof carries the plant into place. The plant moves as one rigid body that turns about its flower, and the flower slides to its place over the first 0.8 of the turn. That keeps the plant 6 units inside the frame and takes the roots more than 8 units clear of the waiting filter. The roots turn back by the same angle about the foot, so they keep hanging, and they swing as one loose bundle, behind the foot while it speeds up and ahead of it when it stops. The scene lasts 5.07 s, and every beat from the slide of the filter on comes 0.6 s later than in the other cuts.

| Beat of the root cut | Duration | Easing |
| --- | --- | --- |
| rest, the plant upright at the left and the filter at its waiting place | 0.5 s | |
| plant carried into place, turning 60° about its flower while the flower slides 31 units to the left | 0.6 s | `SWAY` |
| roots trail 10° behind the foot, swing 9° ahead of it as the plant stops, then settle | 0.2 s, 0.42 s, then swings of 5°, 2.5° and 1° in 0.8 s | `SWAY` |
| filter slides under the roots | 0.6 s | `ARRIVE` |
| blade arrives 6 units above the root, its tip above the cut | 0.65 s | `ARRIVE` |
| blade slides in 12.6 units and sets its edge, its tip at the crown | 0.2 s | `SWAY` |
| blade draws back through the cut, 13.4 units to the cut and 58 units on in one stroke | 0.29 s, 0.16 s | `GRAVITY`, `ARRIVE` |
| stem recoil about the 60° at which the staging holds it | as the leaf cut | `ARRIVE`, `SWAY` |
| roots swing after the stem, 0.12 s behind it | swings of 4°, 2.8°, 1.6° and 0.6° in 1.06 s | `SWAY` |

The cut of a root with scissors (`root-scissors-cut-motion.mp4`) plays in the same staging and is approved by Luca. The plant, the roots and the filter keep the beats of the root cut, and the scissors keep those of the leaf cut, 0.6 s later. The scissors bite at 2.72 s and are closed by 2.84 s.

The staging leaves the finger rings 3.6 units of room at the bite, so they pass the frame edge while the scissors approach, by up to 6.9 units at the right and 5.0 units at the top. Luca accepted that. The scissors stand whole inside the frame from 2.67 s to 3.07 s.

The open lower blade lies over the root before the cut and leaves 67 % of it in view at the least. The paper outline of the closing upper blade takes about 40 square units out of the crown for 0.3 s.

The cut of a fruit with scissors (`fruit-scissors-cut-motion.mp4`) is approved by Luca. It plays the beats and the timings of the leaf cut in a scene of 5 s. A cluster is cut on its stalk just above the berries ([Montana State University](https://agresearch.montana.edu/warc/guides/grapes/managing-vineyard/harvesting-quality-grapes.html)), with scissors or hand shears ([Iowa State University Extension](http://yardandgarden.extension.iastate.edu/how-to/harvesting-and-storing-small-fruit)).

The cut of the fruit sits high on the plant. With the cluster over a filter at its mark, the cut lies 57.5 units below the top edge of the frame. The scissors are 115 units long, and their finger rings pass that edge for as long as they are in the scene, by 11.1 units at the open bite. Luca decided that the staging of the fruit lowers its scene by 15 units. The plant stands 15 units lower, the filter waits and catches 15 units below its mark, and the filter is carried to the end place of every cut, 26 units to the right and 7 units up. At that height the scissors stand whole inside the frame from 2.07 s to 2.60 s, with 3.9 units of room at the open bite, and the rings pass the top edge by up to 3.7 units while the scissors approach. The waiting filter rests 6 units above the bottom edge.

Luca passed over two alternatives.

| Alternative | What it gives up |
| --- | --- |
| the plant and the filter stay at their marks, and the rings stay cut by the top edge through the cut | scissors whole inside the frame at the bite |
| the scissors come in at 10° down to the left | the stalk heads 18° down to the right at the cut, so the axis of the scissors crosses it at 28° where a heading of 20° gives 38°. The shut blades lie along the top of the arch, and a scalpel on the fruit takes the same heading |

Lowering the plant alone fails. The filter at its mark then slides in through the lowest berry, and its front wall hides 12 % of the berries before the cut.

The open lower blade leaves 94 % of the berries and 83 % of the green stalk in view at the least. The paper outline of the closing blades takes at most 20 square units out of the stump of the stalk, for 0.2 s.

The cut of a fruit with a scalpel (`fruit-scalpel-cut-motion.mp4`) is settled with Luca. It plays the beats of the flower cut without the bend of the stem, in a scene of 5 s. A grape razor takes a cluster by the same cut on its stalk as shears do ([Montana State University](https://agresearch.montana.edu/warc/guides/grapes/managing-vineyard/harvesting-quality-grapes.html)), and a scalpel cuts with the belly of its blade in one smooth stroke ([University of Washington](https://sites.uw.edu/uwgensurgtechskills/instrument-handling-scalpels/), [University of Saskatchewan](https://wcvm.usask.ca/vsac205/Lab1/scalpels.php)).

The scalpel takes the heading of the scissors and crosses the stalk at 38°. The cut sits just past the top of a narrow arch, and the tip of a blade at its bite ends 1.2 units from the centre line of the rising side of that arch. The staging gives the scalpel 12 units of room past the cut, which is its reach at the bite. The blade hovers 14 units behind its bite, slides in 15 units along its own line in 0.2 s, draws back 12 units to the cut in 0.29 s and 58 units on in 0.16 s. Its handle ends 31.1 units inside the frame at the bite.

The blade lies along the top of the arch while it cuts. With its paper outline it covers up to 39 % of the stalk, and more than 10 % of it for 0.35 s. The berries stay whole in view, and 89 % of the green stalk at the least.

Luca passed over two alternatives.

| Alternative | What it gives up |
| --- | --- |
| the cut sits 10 units farther along the stalk, for both tools. A scalpel there covers 20 % of the stalk and crosses it at 66° | the lower blade of the open scissors lies over the two top berries, and 85 % of the berries stay in view at the least |
| the scalpel comes in at a heading of its own, 35° down to the left | the blade still covers 37 % of the stalk, and the handle ends 7 units from the top edge at the bite |

The cut of a leaf with a scalpel (`plans/animations/collection/proof/leaf-cut-scalpel.mp4`) is approved by Luca. It plays the beats of the fruit cut with a scalpel in the staging of the leaf, in a scene of 5 s. The scalpel takes the heading of the scissors and crosses the stalk at 42°. The staging gives it 12 units of room past the cut, which is its reach at the bite and leaves the blade 5.0 units short of the stem. The blade hovers 14 units behind its bite, slides in 15 units along its own line in 0.2 s, draws back 12 units to the cut in 0.29 s and 58 units on in 0.16 s. Its handle ends 31.5 units inside the frame at the bite, and the scalpel stands whole inside the frame from 1.30 s to 2.27 s.

The blade lies across the stalk while it cuts. With its paper outline it covers up to 67 % of the green stretch of the stalk, and more than 10 % of it for 0.37 s. The leaf itself stays whole in view, and the scalpel hides none of it once it falls.

Luca chose that room and passed over two alternatives, shown beside it in `plans/animations/collection/proof/leaf-cut-scalpel-rooms.pdf`.

| Alternative | What it gives up |
| --- | --- |
| a room of 15.3 units, where the blade sets its edge 3.3 units past its bite and draws back 15 units to the cut | the clear paper between the blade and the stem, which the paper outline of the blade then meets. The blade covers up to 76 % of the green stretch of the stalk |
| a room of 18.7 units, where the blade sets its edge 6.7 units past its bite and draws back 19 units to the cut | a blade clear of the plant. The blade meets the stem and its hover lies on the stump of the stalk. The blade covers up to 83 % of the green stretch of the stalk |

A scalpel and a gouge wait out of the frame on their own line, 160 units behind the bite or as far as their ink needs to lie 1 unit past the edge they leave through. At its heading of 40° the scalpel of the leaf leaves through the top edge and waits 167 units behind its bite.

The cut of bark with a gouge on the tree is the scene `bark-cut-gouge` of `cut.rs`, which lasts 4.47 s. Luca accepted it on the clip `plans/animations/collection/proof/bark-cut-gouge-model-comparison.mp4`. The gouge stays rigid at 45° through the whole stroke, since a scooping turn would swing its handle into the crown. It is pushed straight down the flank from the upper end of the strip to the lower one, and the strip tilts out about its lower end while the edge runs under it. Wood that an edge at a wide angle lifts splits ahead of the tool and bends away ([Naylor and Hackney 2013](https://bioresources.cnr.ncsu.edu/resources/a-review-of-wood-machining-literature-with-a-special-focus-on-sawing/)). The strip is drawn in front of the blade, so the gouge reads as sliding under the bark. Once the strip is cut the gouge flicks it by its middle towards the filter. The strip turns on the way the gouge levered it and falls to the floor of the filter, behind its front.

| Beat of the bark cut | Duration | Easing |
| --- | --- | --- |
| gouge arrives 9 units back along its own line, turned 4° | 0.65 s | `ARRIVE` |
| edge sets down on the upper end of the strip | 0.2 s | `SWAY` |
| gouge pushed 28.9 units down the flank, the strip tilting out 14° about its lower end | 0.29 s | `GRAVITY` |
| gouge runs on 3.5 units | 0.16 s | `ARRIVE` |
| gouge flicks the free strip by its middle, 10 units towards the filter and 8 up | 0.12 s | `GRAVITY` |
| strip turns on the way the gouge levered it and falls to the floor of the filter | by the mechanics | |
| gouge leaves up to the right, to where it came in from, 7° steeper than its own line | 0.69 s | `GLIDE` |
| tree leans 0.6° as the gouge levers, and its crown sways 0.1° in the wind | by the mechanics | |

| Beat | Duration | Easing |
| --- | --- | --- |
| rest at the start | 0.5 s | |
| a thing enters | 0.6 s | `ARRIVE` `(0.22, 1, 0.36, 1)` |
| anticipation | 0.2 s | `SWAY` `(0.37, 0, 0.63, 1)` |
| approach | 0.17 s | `GLIDE` `(0.65, 0, 0.35, 1)` |
| snip | 0.12 s | `GRAVITY` `(0.333, 0, 0.667, 0.333)` |
| stem recoil | five swings in 1.0 s from 5° (5, 3.2, 1.8, 0.8, 0) | `SWAY` |
| drop into the filter | 0.3 s | `GRAVITY` |
| catch dip | 5 units down in 0.1 s, back in 0.3 s | `ARRIVE`, `SWAY` |
| carry | 0.45 s | `GLIDE` |
| check pop | to 1.18 in 0.18 s, to 1 in 0.14 s | `ARRIVE`, `SWAY` |
| rest at the end | at least 0.6 s | |

Luca approved the motion of C6 Sample photo on the clip `plans/animations/collection/proof/sample-photo.mp4`, which plays the scene on the engine. The scene lasts 4.87 s before its seam. The plant sways while the brackets come in. The photograph comes out where the glint was as the camera draws back, and the brackets leave upwards and downwards once it rests (measures in `plans/collection-animations.md`).

| Beat of the sample photo | Duration | Easing |
| --- | --- | --- |
| plant sways 1.2° and returns | 0.55 s each way | `SWAY` |
| brackets come in from outside the corners of the frame, their ink 6 units past its edges | 0.6 s | `ARRIVE` |
| brackets open 2 units wider | 0.2 s | `SWAY` |
| brackets shut 2 units past their place | 0.12 s | `GRAVITY` |
| brackets settle | 0.3 s | `SWAY` |
| glint pops as the brackets shut, rests 0.1 s and shrinks to nothing | as the check, then 0.18 s | `ARRIVE`, `SWAY`, then `GLIDE` |
| photograph grows from nothing, falls 120.25 units and crosses 7.3 units to its place, turned 14° at first and 6° as it lands | 0.45 s | `GRAVITY` downwards, `GLIDE` sideways, in size and in turn |
| camera draws back and leaves the subject at the left | 0.8 s | `GLIDE` |
| photograph dips 3 units and swings 2° past level | 0.1 s down and 0.3 s back, 0.22 s over and 0.18 s back | `ARRIVE`, `SWAY` |
| brackets leave, the upper pair upwards and the lower pair downwards, 40 units | 0.6 s | `GLIDE` |
| check pop | as the leaf cut | `ARRIVE`, `SWAY` |
| plant sways 1° the other way and returns | 0.3 s each way | `SWAY` |

## Cold cue

Luca approved the cue on the transport box. Six snowflakes of radius 13 to 17 move around the cold thing on a loop of 4.8 s with no seam. Each has its own path and its own moment, and three or four show at once.

| Flakes | Path |
| --- | --- |
| two | leave the top, rise about 20 units, then fall 120 units down a side |
| two | appear beside a top corner and fall 90 units down that side |
| two | appear high above the thing and sink 45 units towards its top |

A flake sways 10 to 20 units sideways between stops of its own, turns 45 to 90° over its life of 2.4 to 3.4 s, grows from nothing in 0.5 s and shrinks to nothing over its last second. No flake crosses ink. A static drawing shows three flakes, two above the thing and one beside it.

A vessel of a cryogenic liquid also sheds fog. Closed, a little seeps from under its loose cap. Open, more wells out of the neck. Either way it is drawn in the light stroke as broken scalloped wisps that fall down both sides of the vessel and spread at its foot. It never closes into a cloud around the vessel and never rises.

## Technique

Rigged throughout. A scene is built from transforms of parts (translate, rotate, scale per axis) and from opacity at the seam, with no frame sequence, so any drawing fits a slot. A plant that bends in a cut is the exception, since the mechanics of `svgoat` redraw its paths as it bends.

A part that a cut takes is a part of the drawing of its plant. The cut frees it as an instance of its own, which falls by the mechanics of `svgoat` (`cut` of `aps-animations/src/scenes/cut.rs`). A plant that is carried into its staging turns about its flower while the flower slides, and its roots hang by their weight on the foot.

A strip of bark turns on the far end of its cut. The gouge is drawn behind the tree, so the strip stands in front of its blade. In the key poses of the sheet the gouge stands between the tree and the strip, at the far end of the strip once the strip is cut (`stroke()` in `style_sheet.py` gives that travel to the sheet).

The brackets of a viewfinder are four instances of one drawing, one at each corner of its view. A photograph is a card that holds its picture inside it, a reduced still of its subject (`aps-animations/src/scenes/photograph.rs`). The picture is drawn between the paper and the frame of the card.

A filter that folds is cut along its fold lines into panels, each by a clip path. The panel that folds scales onto its fold line, and its turned side is a panel of its own that scales open from that line. A turned side that a later fold crosses is cut at that fold line into pieces, the outer ones inside the panels that fold later. A panel that folds laps 2 units over the line it folds onto, so no gap opens beside the panel that stays, and the paper outline of a cut panel stops 1 unit inside its cut, since a clip edge that is smoothed lets the outline show through the fill.

The corners that folding leaves on the folded filter are round, by F9. The panel that never moves and the middle piece of the turned seal are cut on the seal fold by a clip path whose corners turn on the radius of a corner. The outer pieces of the seal lap that radius over the side folds, so they cover those corners until their sides fold.

## Enforcement

Candidate checks for a `svgoat` style profile.

- Paints are limited to the roles.
- Two subjects of one scene never share a colour.
- Stroke widths are limited to the constants at every instance scale, with round caps and joins.
- A rest pose holds no gradient, filter, pattern or partial opacity.
- The smallest feature is measured on a raster of every rest pose.
- The picture inside a photograph is left out of the checks of stroke widths and of the smallest feature.
- The insects of the habitat, which are shrunk with their strokes, its woodpecker and the line of paper between its two boletes are left out of the check of the smallest feature.
- Ink coverage and subject box stay inside their bands in every scene.
- Every scene has a rest pose at both ends.
- Every part a template can collect has a cut and a piece, and every tool a bite point.

`aps-animations/tests/corners.rs` holds F9 on the drawings of `plans/animations/collection/assets`. A filled shape and a line of the shell width turn at once by less than 20 degrees, a rectangle carries a corner radius, and a line of the shell width bends on its inner side on a radius of 1 unit or more. The test names the drawings it leaves free (what lives, the pieces, the drop and the glints), the four tools whose points may turn by more than 110 degrees, and the brackets. A corner where two shapes of one paint meet and a corner a clip path cuts are outside what it reads.

The test `kind_icons_show_no_corner` of the same file holds F9 on the eighteen icons of `icons/kinds`, read by their classes. A shape of the classes `ink`, `mass` or `hole` and a line of the class `shell` turn at once by less than 20 degrees, and a line of the class `shell` bends on its inner side on a radius of 0.25 units or more. The lines of the classes `light` and `cut` are too thin to show a corner. The test skips an element of the class `free` and lets an element of the class `pointed` turn by more than 110 degrees.

## Open questions

1. Whether F16, S6 and S7 hold.
2. How seeds are drawn.
3. Whether the ink band binds the rest a scene opens on. C6 opens on the plant alone, which covers 6.0 % of the frame, and holds 8.0 % and more from its first key pose on. Luca approved its clip with that opening.

## Files

| File | Content |
| --- | --- |
| `plans/animations/style/style_sheet.py` | holds the constants, every drawing, the parts, the stagings and the storyboards, reads the palette from `style/theme.css` |
| `plans/animations/style/kind_icons.py` | the icon weights, the eighteen kind icons keyed by typed template table, and the generic asset model drawing |
| `plans/animations/style/build_sheet.py` | generator of the sheet from the two files above and from the frames of `cargo xtask stills` |
| `xtask/src/stills.rs` | the task `cargo xtask stills`, which writes the frames of a Rust scene at given seconds |
| `aps-animations/src/scenes/` | the scenes, one Rust function each, composed on `svgoat` |
| `plans/animations/style/style-sheet.pdf` | the sheet, light scheme then dark scheme |
| `plans/animations/style/style-sheet-{light,dark}.svg` | the same as SVG |
| `plans/animations/style/cut-motion.mp4` | proof of C11 Cut, a leaf with scissors |
| `plans/animations/style/flower-cut-motion.mp4` | proof of C11 Cut, a flower with a scalpel |
| `plans/animations/style/root-cut-motion.mp4` | proof of C11 Cut, a root with a scalpel on the lifted plant |
| `plans/animations/style/root-scissors-cut-motion.mp4` | proof of C11 Cut, a root with scissors on the lifted plant |
| `plans/animations/style/fruit-scissors-cut-motion.mp4` | proof of C11 Cut, a fruit with scissors |
| `plans/animations/style/fruit-scalpel-cut-motion.mp4` | proof of C11 Cut, a fruit with a scalpel |
| `plans/animations/collection/proof/leaf-cut-scalpel.mp4` | clip of C11 Cut, a leaf with a scalpel, on which Luca approved the scene |
| `plans/animations/collection/proof/bark-cut-gouge-model-comparison.mp4` | clip of C11 Cut, bark with a gouge on the tree, on which Luca accepted the scene |
| `plans/animations/style/cold-motion.mp4` | proof of the cold cue on the transport box |
| `plans/animations/collection/proof/sample-photo.mp4` | clip of C6 Sample photo, on which Luca approved the scene |
| `plans/animations/style/options/sample-photo-storyboard.pdf` | storyboard of C6 with the candidates of its flash, of its picture and of its ending |
| `plans/animations/collection/proof/ecosystem-photo.mp4` | clip of C5 Ecosystem photo, on which Luca approved the scene |
| `plans/animations/collection/proof/label-photo.mp4` | clip of C8 Label photo, on which Luca approved the scene |
| `plans/animations/collection/proof/labelled-sample-photo.mp4` | clip of C6 Sample photo of a labelled plant, on which Luca approved the scene |
| `plans/animations/collection/proof/detail-photo-leaf.mp4`, `detail-photo-flower.mp4`, `detail-photo-herbivory.mp4`, `detail-photo-refuge.mp4` | clips of the four variants of C7 Detail photo, on which Luca approved the scenes |
| `plans/animations/collection/proof/leaf-wrap.mp4` | clip of C12 Wrap, on which Luca approved the scene |
| `plans/animations/collection/proof/tube-scan.mp4` | clip of C13 Tube and scan, on which Luca approved the scene |
| `plans/animations/collection/proof/box-preserve.mp4` | clip of C14 Preserve, on which Luca approved the scene |
| `plans/animations/style/options/box-storyboards-lying.png` | the storyboard of C14 with the tube laid on the dry ice, the box in ink and in `accent`. Luca chose the blue box. Drawn by `lying.py` in `/mnt/nvme/scratch/luca/collection-engine/box/` |
| `plans/animations/collection/proof/box-preserve-dry-ice-grains.mp4` | clip of C14 Preserve with the dry ice as grains, C2 of `plans/lab-animations.md`, on which Luca approved the scene |
| `plans/animations/style/options/dry-ice-grain-sizes.png` | the grains of dry ice of C14 at a radius of 2.2, 3 and 4 units, in plain ink and with a paper edge, each at rest, under the landing tube and at the end. Luca chose row D, radius 3 with a paper edge. Composed by `ice_probe.rs` in `/mnt/nvme/scratch/luca/collection-engine/pilot/` |
| `plans/animations/collection/proof/box-freeze.mp4` | clip of Freeze, the box put into the −70 °C freezer, on which Luca approved the scene |
| `plans/animations/style/options/freezer-forms.png`, `freezer-tones.png`, `freezer-box.png` | the stills of Freeze, an upright freezer beside a chest freezer, the freezer in `second` and in ink with and without its reading, and the small box with the tube shrunk with its strokes beside the box with the dry ice alone. Luca chose the upright freezer, ink with its temperature, and the tube on the dry ice. Drawn by `forms.py` in `/mnt/nvme/scratch/luca/collection-engine/freezer/` |
| `plans/animations/collection/proof/box-retrieve.mp4` | clip of Retrieve, the box taken out of the freezer, on which Luca approved the scene |
| `plans/animations/collection/proof/tube-retrieve.mp4` | clip of the tube taken out of the box, L2 of `plans/lab-animations.md`, on which Luca approved the scene |
| `plans/animations/collection/proof/tube-retrieve-no-dry-ice.mp4` | clip of the tube taken out of a box with no dry ice, C2 of `plans/lab-animations.md`, on which Luca approved the scene |
| `plans/animations/collection/proof/tube-dry.mp4` | clip of the tube put into the freeze dryer, L3 of `plans/lab-animations.md`, on which Luca approved the scene |
| `plans/animations/collection/proof/tube-dried.mp4` | clip of the tube taken out of the freeze dryer, L4 of `plans/lab-animations.md`, on which Luca approved the scene |
| `plans/animations/collection/proof/packet-weigh.mp4` | clip of the packet weighed on the balance, L5 of `plans/lab-animations.md`, on which Luca approved the scene |
| `plans/animations/style/options/tube-out-storyboards.png` | four storyboards of the tube taken out of the box, which differ in the code that is read and in how close the camera stands. Luca chose row C. Drawn by `tube_out.py` in `/mnt/nvme/scratch/luca/collection-engine/lab/` |
| `plans/animations/style/options/retrieve-endings.png` | the beats of Retrieve and four last poses, the door open or shut again, with and without snowflakes around the box. Luca chose the open door without snowflakes. Drawn by `ends.py` in `/mnt/nvme/scratch/luca/collection-engine/retrieve/` |
| `plans/animations/collection/proof/blade-clean.mp4` | clip of Clean the blade, the blade of the scalpel wiped with a wetted paper before a cut, on which Luca approved the scene |
| `plans/animations/style/options/clean-forms.png`, `clean-tones.png` | the stills of Clean the blade, a wash bottle that wets the paper beside a spray bottle that wets the blade, and everything in ink beside the paper in `accent` with the bottle in `second`. Luca chose the wash bottle and ink. Drawn by `forms.py` in `/mnt/nvme/scratch/luca/collection-engine/clean/` |
| `plans/animations/style/options/tube-move-A.mp4`, `tube-move-B.mp4` | the two candidate moves that take the packet of the wrap into the tube. Luca chose A, the camera that travels down with the packet. Drawn by `moves.py` in `/mnt/nvme/scratch/luca/collection-engine/tube/` |
| `plans/animations/style/options/tube-tones.png` | four tones for the tube beside the packet, under typical vision and under simulated deuteranopia. Luca chose the darker violet. Drawn by `tones.py` in `/mnt/nvme/scratch/luca/collection-engine/tube/tones/` |
| `plans/animations/style/options/tube-scan-poses.png` | the four key poses of C13 as the tracks hold them |
| `plans/animations/style/options/wrap-fold-A.mp4`, `wrap-fold-B.mp4` | the two candidate folds of C12, the top turned down once or twice before the sides fold over. Luca chose the top turned down twice. Drawn by `folds.py` in `/mnt/nvme/scratch/luca/collection-engine/wrap/` |
| `plans/animations/style/options/habitat-candidates.pdf` | three candidate habitats for C5, each with the shot and the end pose of its photograph |
| `plans/animations/style/options/habitat-combined.pdf` | the habitat Luca approved, its three insects enlarged, and three ways the plant to collect stands in it |
| `plans/animations/style/options/label-stake-candidates.pdf` | three candidate label stakes for C8, each beside the plant, enlarged and in the end pose of its photograph. Drawn by `candidates.py` in `/mnt/nvme/scratch/luca/collection-engine/label/` |
| `plans/animations/style/options/label-closing-candidates.pdf` | three ways the frame of C8 closes on the name plate, each at the shot and at the end pose. Drawn by `closing.py` in the same folder |
| `plans/animations/style/options/label-photo-storyboard.pdf` | the four key poses of C8 with the small viewfinder, and the name plate as it would stand in the sample photo and in the cut. Drawn by `storyboard.py` in the same folder |
| `plans/animations/style/options/detail-photo-candidates.pdf` | the four variants of C7 Detail photo that Luca chose, the leaf to collect, the flower, a monarch caterpillar that eats a leaf and a clutch of ladybird eggs under a leaf, each at the shot, at the end pose and enlarged. Drawn by `details.py` in `/mnt/nvme/scratch/luca/collection-engine/detail/` |
| `plans/animations/style/reference/` | the three reference clips and their contact sheets |
