# Lab animations

Goal. Every step of the lab procedure that turns a frozen field sample into a weighed extract shows a short animation, composed with the drawings, the choreographies and the engine of `plans/collection-animations.md`. The look and the motion follow `plans/animation-style.md`.

Status. Ground breaking. The scene list below is a draft from Luca's description and from his five answers of 2026-12-06 under "Settled with Luca". He chose the form of every instrument on the sheets of "Stills of the forms" and the storyboards of L2, L3, L4, L5, L6 and L7, each under the section of its scene. Six scenes exist and he approved each on its clip, `box-retrieve`, `tube-retrieve`, `tube-dry`, `tube-dried`, `packet-weigh` and `fraction-weigh`. The playlist `freezer-to-balance` plays the six with the joins he chose or approved on clips. He approved its first four scenes whole on `plans/animations/collection/proof/freezer-to-dryer.mp4`. Beside it `freezer-to-balance.mp4` plays the first five and `freezer-to-balance-with-fraction.mp4` the six. L7 has its storyboard and the scene `balls-drop`, which he approved on its clip on 2026-12-09.

Sources. Luca's description of 2026-12-06, quoted below. The procedure kinds of `asset-procedure-schema` under `sql/shared-schema/004-shared-procedures/`. The stakeholder document of the field collection, which says that the lab procedure splits one sample into a grinding vial and an extract vial, each with its own QR code. No stakeholder document describes the lab procedure itself.

Luca's description. "Taking the box out of the freezer, the falcon out of the box, and placing the falcon (with the holed up cap) in the dry freezer, then taking it out, weighing the coffee filter packet so as to determine the weight of the sample by subtraction, weighing a given amount of the material fractioning the original directly in a new viable for grinding, placing 3 steal balls in it, place it in a grinder and grind, then take it out, add ethanol and again wet grind, then place in a centrifuge with correct counter balancing, centrifuge, then take it out and take out the extract with a pipette, and place it in a smaller extract vial, weighing it so again as to measure quantity of the completed product."

## What carries over from the collection

| Thing | Where it stands |
| --- | --- |
| decisions D1 to D3, D6, D9, D10 and D14 | `plans/collection-animations.md`, "Decisions" |
| canvas, beat, confirmation, joins, motion quality | `plans/collection-animations.md`, "Standards" |
| engine | `svgoat` at the pin of D13 |
| drawings | `freezer`, `box`, `tube`, `packet`, `filter`, `code-plate`, `scan-line`, `scan-bar`, `snowflake`, `check`, `drop`, `wash-bottle` in `plans/animations/collection/assets/` |
| scene | `box-retrieve`, which Luca approved, plays the box out of the freezer |
| illustration | `plans/animations/bead-milling.svg`, a loop of a vial with beads that grinds, drawn before the style was settled |

## Scenes, a draft

The shot of every scene is `bench`, containers and instruments only, unless its storyboard says otherwise. The numbers are those of this plan.

| # | Step | Procedure kind of the schema | Cast | Beats, a draft |
| --- | --- | --- | --- | --- |
| L1 | Box out of the freezer | retrieval | `freezer`, `box` with its tube inside | the scene `box-retrieve` |
| L2 | Tube out of the box | retrieval | `box`, `tube` with its sample inside, the marks of the scanner | the scene `tube-retrieve`. The lid lifts off a box that holds no dry ice, the tube rises from its floor and turns upright, the camera closes in on it, a line of light sweeps its code, check |
| L3 | Tube into the freeze dryer | freeze-drying | `tube` with its sample inside, `freeze-dryer`, `drop`, `reading` with the signs `sign-0` to `sign-9`, `sign-h`, `sign-minus` and `sign-degree`, the marks of the scanner | the scene `tube-dry`. A line of light sweeps the code of the freeze dryer while the tube waits beside it, the chamber lifts off, the tube drops into the rack on the base, the chamber comes down, the display reads the cold and counts the time through five readings up to the duration of the step while three drops leave the tube, check |
| L4 | Tube out of the freeze dryer | none of its own, the end of the freeze-drying | `tube` with its sample inside, `freeze-dryer`, `reading` with the signs `sign-0` to `sign-9`, `sign-h`, `sign-minus` and `sign-degree`, the marks of the scanner | the scene `tube-dried`. The chamber lifts off, the tube rises out of its rack and comes out to the right, the camera closes in on it, a line of light sweeps its code, check |
| L5 | Weigh the packet | weighing | the balance B2 with a code plate, `tube`, `packet`, the marks of the scanner | the storyboard of "L5, the packet on the balance". The cap is unscrewed and leaves by the top, the packet rises out of the tube, the camera follows it to the balance, a line of light sweeps the code of the balance while the packet waits above the pan, the packet lands and stands alone on the pan, the pan gives and comes back, the line of the display swings and lies level, check (S1) |
| L6 | Fraction into the grinding vial | fractioning | the balance B2, a rack of two plates, the grinding vial G1 with its code, `packet`, the open filter, tweezers, pieces of the dried sample, the marks of the scanner | the storyboard of "L6, the fraction into the grinding vial". The packet leaves the pan and unfolds with the camera on it, tweezers take a piece and the camera follows it to the vial that hangs in its rack on the balance, a line of light sweeps the code of the vial while the piece waits above it, the pieces go in one by one and the pan gives under each, the line of the display swings and lies level, check (S2) |
| L7 | Three steel balls | the beads of ball milling, `bead_count` 3 | the balance B2, the rack of two plates, the grinding vial with its pieces, three steel balls | the scene `balls-drop`, on the storyboard of "L7, the three steel balls". The camera closes in on the vial, three balls wait in a row above its mouth and drop in one after the other, the pan gives under each and the pieces hop, the cap swings shut, check |
| L8 | Dry grind | ball milling | the grinding vial, a mill | the vial is clamped into the mill, the mill shakes, the pieces turn to powder, check |
| L9 | Add ethanol | pouring | the grinding vial, the ethanol bottle with the dispenser F2 | the dose shows in the see-through cylinder, goes into the vial and its level rises over the powder, check (S3) |
| L10 | Wet grind | ball milling | the cast of L8 | L8 with the liquid in the vial, which takes the colour of the extract |
| L11 | Centrifuge | centrifuging | a centrifuge, the grinding vial, a blank vial | the vial goes into the rotor and a blank vial of the same weight goes in facing it, the lid shuts, the rotor spins, the pellet settles under a clear liquid, check (S4) |
| L12 | Take the extract | supernatant collection | the grinding vial, a pipette, an extract vial | the pipette draws the liquid above the pellet and releases it into the extract vial, a line of light sweeps the code of the vial, check |
| L13 | Weigh the extract | weighing | a balance, the extract vial | the full vial goes on the balance once, the balance settles, check (S5) |
| L14 | Extract vial into its box | storage | the extract vial, the vial box | the vial rises off the balance and turns its cap up, goes into place A1 of the box seen from above, the box is seen from its front, its lid comes down, a line of light sweeps the code of the box, check. `extract-store`, under "L14 and L15, the extract put away" |
| L15 | Vial box into the deep freezer | freezing | the vial box, the deep freezer | the camera draws back from the shut box to the open freezer, a line of light sweeps the code of the freezer, the box goes onto the upper shelf, the door shuts, the flakes come, check. `vial-box-freeze`, under "L14 and L15, the extract put away" |

Defaults of the schema that a scene may show. Freeze-drying runs at 203.15 K and 4 Pa for 259,200 s. Ball milling runs at 25 Hz for 150 s with three beads. Centrifuging runs at 13,000 rpm for 120 s at 293.15 K.

## Drawings to make

A balance, tweezers, a grinding vial, a rack of two plates for the vials, a steel ball, a mill, an ethanol bottle with its dispenser, a centrifuge with its rotor, a blank vial, a pipette, an extract vial, the dried sample in pieces and as powder, a pellet and a liquid level. The form of each is chosen by Luca on stills, as the freezer was. The freeze dryer stands in `plans/animations/collection/assets/` as `freeze-dryer` with the parts `body`, `chamber` and `rack`, the rack at the size of the tube of L3.

## Stills of the forms

Two sheets hold one row per instrument and one still per form, `plans/animations/style/options/lab-instrument-forms-one.png` and `lab-instrument-forms-two.png`, drawn by `/mnt/nvme/scratch/luca/collection-engine/lab/forms.py`. Every instrument is ink, the tube is `second`, the packet is `accent`, and the sample and the extract are `sample`. The sheets draw the two vials in ink, and their colours stand under open point 9. Tweezers, the steel ball and the blank vial have one form each and stand on no sheet.

| Row | Instrument | 1 | 2 | 3 | Luca's choice |
| --- | --- | --- | --- | --- | --- |
| A | freeze dryer | see-through chamber on a base | manifold with a flask hung on each port | cabinet with a door | A1, and "I believe we need to illustrate coldness and time passing, providing a placeholder value like 24 hours" |
| B | balance | pan inside a draft shield | open pan | beam and two pans, with no display | B2 |
| C | mill | two cradles, each clamping a vial lying down | vials standing on a plate under a hood | one arm clamping one standing vial | C2 |
| D | centrifuge | from the front with its lid open | from above | cut open from the front, after the spin | "Both, depending on the scene goal", asked with D2 to load and D3 for the spin as one option. D2 where the scene shows the two facing vials, D3 where it shows the spin and the pellet |
| E | pipette | adjustable micropipette with a tip | glass pipette with a rubber bulb | none | E1 |
| F | ethanol dispenser | bottle top dispenser with a solid piston housing | bottle top dispenser whose see-through cylinder shows the dose | no dispenser, the micropipette of row E | F2 |
| G | grinding vial | pointed foot and hinged snap cap | round foot and screw cap | steel jar, which hides what it holds | G1 |
| H | extract vial | glass vial with a neck and a screw cap | short microtube with a snap cap | straight glass vial with a cap as wide as itself | H2 |

What the choices bring with them. F2 makes L9 a pouring step. G1 and H2 have a pointed foot and stand in a holder wherever they wait, the balance included. The mill C2 holds its vials standing, so the vial of L7 goes into it as it is.

A third sheet, `plans/animations/style/options/lab-open-point-stills.png`, drawn by `/mnt/nvme/scratch/luca/collection-engine/lab/points.py`, holds one row for each of three points those choices raised. Its rows carry letters of their own, so this plan names its forms in words outside the table below.

| Row | Point | 1 | 2 | 3 | 4 | Luca's choice |
| --- | --- | --- | --- | --- | --- | --- |
| A | how the freeze dryer shows the cold and the time | display reads the time, snowflakes fall | display reads the cold above the time | display reads the cold, a clock turns | no numerals, a snowflake and a clock | A2 |
| B | what holds a microtube upright | low block with a well | rack of two plates, the vial hanging by its rim | small see-through beaker | none | B2 |
| C | where the two microtubes carry their code | on the side, above what they hold | on the lid, read from above | on a flag beside the tube | none | C1 |

What these choices bring with them. The display of the freeze dryer reads numerals, which F11 of the style allows it as it allows the display of the freezer. The sheet shows −70° and 24h as placeholders. The rack hangs a vial by its rim, and on the stills its upper plate covers the top of a code on the side of the vial.

## Settled with Luca

His answers of 2026-12-06 to five questions asked through Telegram.

| # | Question | Answer |
| --- | --- | --- |
| S1 | What stands on the balance in L5 and what is subtracted | the packet alone, taken out of the tube. The known weight of one empty filter is subtracted |
| S2 | How the fraction of L6 travels from the packet into the grinding vial | tweezers, piece by piece |
| S3 | What adds the ethanol in L9 | "We use a measured dispenser, but a micropipette may be fine here" |
| S4 | What balances the vial in the centrifuge | a blank vial of the same weight |
| S5 | How the weight of the empty extract vial is known | a known weight per vial model, so only the full vial is weighed |

S1 and S5 make each weighing one scene with one thing on the balance. The subtraction is a computation of the app and no scene plays it.

## L2, the tube out of the box

Luca chose the storyboard on stills, row C of `plans/animations/style/options/tube-out-storyboards.png`, drawn by `/mnt/nvme/scratch/luca/collection-engine/lab/tube_out.py`. Every pose is a pose of the stages of `box-preserve` and `tube-scan` in `style_sheet.py`, so the scene needs no new drawing.

The scene opens on the shut box as `box-freeze` puts it in the freezer, with no dry ice in it, the tube lying on its floor under the lid, with no snowflake and no check. The lid lifts off and leaves by the top right corner. The tube tilts on the edge of its cap, rises and turns upright, its cap leading, until it stands above the open box where it waits at the start of `box-preserve`. The camera closes in 2.08 times on the tube, which brings it to the size and the place it has at the end of `tube-scan` and takes the box out of the frame, its rim 14 units below the bottom edge. A line of light sweeps the code of the tube and the check shows where `tube-scan` shows it. No snowflake falls, as in `box-retrieve`.

| Alternative on the sheet | What the scene keeps instead |
| --- | --- |
| A, the code of the box is read and the tube ends above the box, `box-preserve` backwards | the code of the tube, which says which tube came out |
| B, the code of the tube is read where the tube stands above the box, the scanner at 0.48 of its size | the scanner at the size it has in `tube-scan` |
| D, the code of the box is read, then the code of the tube from close | one scan |

The join from L1. Luca chose it on `plans/animations/collection/proof/freezer-to-tube-mirrored.mp4`, beside a form that fades the freezer out during the first 0.3 s of the move, `freezer-to-tube-freezer-first.mp4`, and he chose the length of its fade on `into-tube-retrieve-form-3.mp4` and the sheet `into-tube-retrieve-forms.png`. `box-retrieve` ends on the box at 0.4167 of its size beside the open freezer, and L2 opens on that box at its full size. The playlist `freezer-to-balance` of `plans/animations/collection/playlists.toml` enters `tube-retrieve` with `camera = 0.7` on `GLIDE` and `to = { x = 203.376, y = 59.332, zoom = 2.399808 }`, a close-in of 2.4 times that lands the box of L1 on the box of L2. The check of L1 fades out over 0.2 s ahead of the move, and the `dissolve` fades L2 in from 0.35 to 0.36 s and the freezer, its door and the box of L1 out from 0.5 to 0.7 s. The box of L1 is shrunk with its strokes and the engine keeps the stroke widths of the scene that fades in, so the two boxes differ in the weight of their lines through the whole move, and the tube in the box shows a pale double for as long as L2 fades in. A fade of 0.01 s is shorter than a frame at 60 frames a second, and the engine takes no fade of zero length. Drawn at 60 frames a second, no frame of the join holds the double, and the lines of the box and of the tube turn from thin to heavy in one frame. On the sheet a fade of 0.2 s holds the double in 5 frames, one of 0.1 s in 3 and one of 0.05 s in 1 (`/mnt/nvme/scratch/luca/collection-engine/lab/join/retime.py`). The freezer stays solid while the camera takes it out of the frame by the left edge, and no part of it shows 0.5 s into the move. The entry of `box-freeze` in `site-to-box` plays the same join the other way. The join runs from 5.0 to 5.9 s of the playlist. Across the switch, drawn by headless Chromium at 720 pixels square, 25 of 518,400 pixels differ, and `check` gives no warning for the playlist. `/mnt/nvme/scratch/luca/collection-engine/lab/join/retime_forms.py` draws the clips and the sheet of the join.

The scene. `tube-retrieve` plays L2 on the engine of D13. Luca approved it on `plans/animations/collection/proof/tube-retrieve.mp4`, three loops of 5.8 s. `tube_retrieve` of `aps-animations/src/scenes/tube_retrieve.rs` composes it, and the test `tube_retrieve_plays_as_its_fixture` of `aps-animations/tests/fixtures.rs` holds it to the scene file `plans/animations/collection/scenes/tube-retrieve.toml`. That file holds ten instances, the box, the tube, the code plate, the lid, the four brackets of the scanner, its line and the check, 37 `tween` steps and one `camera` step. The style sheet shows it in the row "Tube out of the box, four key poses".

| Beat | Seconds | Motion |
| --- | --- | --- |
| rest | 0 to 0.5 | the shut box |
| lid | 0.5 to 1.2 | lifts 36 units to a hover while it turns 12 degrees and the box gives 2 units under the pull, then leaves by the top right |
| tube | 1.2 to 2.1 | rocks 6 degrees on the edge of its cap as it lifts 4.5 units off the floor of the box, rises on `GLIDE` as it turns upright, 5 units past its place, and settles |
| camera | 2.15 to 2.85 | closes in 2.083333 times on the tube on `GLIDE` |
| scan | 2.9 to 4.35 | the scanner of `tube-scan` at its beats |
| check | 4.4 | pops where `tube-scan` shows it |
| seam | 5.22 to 5.62 | fades out and in |

The camera is one `camera` step that targets the tube. The asset `tube` carries a `focus` anchor for it, the point that the middle of the frame shows in `tube-scan`, and every scene built before it comes out of the engine byte for byte as it did without the anchor. The scanner and the check are instances at 0.48 of their size, placed in the world of the box where the camera shows them at the places they have in `tube-scan`. The lid is outside what gives with the box, since one instance takes one step on its height at a time.

Measures, on frames of headless Chromium at 720 pixels square, counting a pixel whose channel is more than 40 of 255 apart. At 5.2 s the scene differs from `tube-scan` at 5.2 s by 13 of 518,400 pixels. While the camera closes in, the top of the cap comes within 1.3 units of the top edge of the frame, since the tube grows about its middle while the camera travels to it. `check` warns `OutOfBounds` for the lid from 1.0 s on, where it waits outside the frame as it does at the start of `box-preserve`. `plans/animations/collection/proof/` also holds `tube-retrieve-replay-comparison.mp4` and `tube-retrieve-contact.png`.

## L3, the tube into the freeze dryer

Luca chose the storyboard on stills, row A of `plans/animations/style/options/dryer-in-storyboards.png`, drawn by `/mnt/nvme/scratch/luca/collection-engine/lab/dryer_in.py`. He chose how the tube stands on `dryer-stand-stills.png` and how the time counts on `dryer-count-stills.png`, both beside it and drawn by `lab/dryer_stand.py` and `lab/dryer_count.py`.

The scene is one held shot. It opens on the freeze dryer with its chamber shut and empty and the tube waiting on its right at 0.48 of its size, the size it has above the box in L2. A line of light sweeps the code plate on the base, as `box-freeze` reads the code of the freezer. The freeze-drying step of the schema names the freeze dryer as its instrument, in the slot `freeze_dried_with`, and the reading is what fills it. The chamber lifts straight off the base and leaves by the top, the tube drops into a rack of two plates that stands on the base, and the chamber comes back down over it. The display reads the cold all along and the time once the chamber is shut, counting up to the duration of the step while water leaves the tube as drops. The check shows at the top right.

The count. The display steps through five readings, none of the time, a quarter, a half, three quarters and the whole of the duration of the step. On the duration, Luca's words are "we are likely to need any possible hourly value configurable". `tube_dry` takes the cold and the duration in whole hours from the app through `Displays` of `aps-animations/src/displays.rs`, and rounds each quarter of the duration to the nearest hour, a half hour up. The scene file reads 24h, so its readings are 0h, 6h, 12h, 18h and 24h, and 72h reads 0h, 18h, 36h, 54h and 72h.

| Alternative on the sheet | What the scene keeps instead |
| --- | --- |
| B, no code is read and the scene opens on the chamber lifting off | the reading of the code of the freeze dryer, which says which instrument dried the tube |
| C, the camera closes in 2.08 times on the tube while it dries, then pulls back | the display in the frame for the whole count |
| D, the chamber lifts off again and the tube comes out before the check, L3 and L4 as one scene | an end on the shut chamber, with L4 as a scene of its own |

The base of the freeze dryer spans 26 to 186 across and 152 to 218 down, the chamber is 100 wide and 112 tall, the tube waits with its foot at (208, 126) and the check stands at (214, 40). The rack is 56 wide and 54 tall, its plates 7 thick with their tops at 98 and 128 down, on two posts 5 wide. The tube stands in it with its foot at (106, 142), 10 units above the base, and the rack is drawn over the tube. The display reads −70° above the time, both placeholders.

The scene. `tube-dry` plays L3 on the engine of D13. Luca approved it on `plans/animations/collection/proof/tube-dry.mp4`, three loops of 7.5 s. `tube_dry` of `aps-animations/src/scenes/tube_dry.rs` composes it, and the test `tube_dry_plays_as_its_fixture` of `aps-animations/tests/fixtures.rs` holds it to the scene file `plans/animations/collection/scenes/tube-dry.toml`. That file holds 36 instances, the tube, the rack, three drops, the chamber, the base, the reading of the cold and the five readings of the time, each a `reading` that holds one instance for each of its signs, the four brackets of the scanner, its line and the check, and 60 `tween` steps. The draw order of the instances is the depth, so the rack covers the tube and the base covers the drops that sink behind it. The style sheet shows it in the row "Tube into the freeze dryer, four key poses".

| Beat | Seconds | Motion |
| --- | --- | --- |
| rest | 0 to 0.5 | the shut chamber, the tube waiting |
| scan | 0.5 to 2.05 | the small brackets grow around the code plate of the base, the line sweeps it, and they shrink |
| chamber off | 2.05 to 2.65 | gives 12 units upwards on `ARRIVE`, then leaves by the top on `GRAVITY`, 165 units up |
| tube | 2.5 to 3.45 | draws back 4 units and tilts 3 degrees, travels on `GLIDE` to 6 units above the rack as it rises, and from 3.15 s levels as it drops in on `GRAVITY` |
| chamber on | 3.55 to 4.7 | comes down to a hover 30 units above the base on `ARRIVE`, seats on `GRAVITY` by 4.3 s, and the freeze dryer dips 2 units under it and recovers |
| count | 4.45 to 5.73 | a reading every 0.32 s, each shrinking to nothing in 0.04 s as the next grows |
| water | 4.55 to 5.91 | a drop every 0.32 s grows at the vent of the cap, darts 37 units to the wall of the chamber, left, right and left, falls along it and shrinks behind the base, 0.72 s each |
| check | 6.0 | pops at the top right |
| seam | 6.82 to 7.22 | fades out and in |

Measures. `check` warns `OutOfBounds` for the chamber from 2.4 to 3.8 s, where it waits above the frame. `plans/animations/collection/proof/` also holds `tube-dry-contact.png`, twenty instants of the scene.

The join from L2. Luca chose it on `plans/animations/collection/proof/tube-to-dryer-fade.mp4`, form B of the sheet `tube-to-dryer-forms.png` beside it, and approved it on `tube-to-dryer-fade-on-b31e20a.mp4` with the sheet `tube-to-dryer-fade-on-b31e20a.png`. `tube-retrieve` ends close on the tube at its full size, and `tube-dry` opens on that tube at 0.48 of it beside the freeze dryer. The entry of `tube-dry` in `freezer-to-balance` has `camera = 0.7` on `GLIDE` and `to = { x = 32.0, y = 95.28, zoom = 1.0 }`, a pull-back of 2.08 times that lands the tube of L2 on the tube of L3. The check of L2 fades out over 0.2 s ahead of the move, together with the box, its plate and its lid, which stand outside the close frame. The `dissolve` fades L3 in from 0.3 to 0.5 s and the tube of L2 out from 0.5 to 0.7 s. The join needs an engine that keeps the stroke widths of a scene while it fades in, which the engine of D13 does (`upstream/svgoat-dissolve-next-scene-strokes-follow-zoom.md`). The join runs from 11.3 to 12.2 s of the playlist. Across the switch, drawn at 720 pixels square, 2 of 518,400 pixels differ. The engine samples the camera path of the move in 21 steps in `freezer-to-balance` and in 22 in a playlist of the two scenes alone, so the frames of the playlist stand up to 0.42 units from those of the approved clip during the move. Form A of the sheet, `tube-to-dryer-cut.mp4`, enters `tube-dry` with `from = { x = 208.0, y = 81.84, zoom = 2.083333 }` and pulls back after the cut. At its cut the wall of the chamber appears at once along the left edge, a band 16 of the 240 pixels of the frame wide, 3.04 % of the pixels. `/mnt/nvme/scratch/luca/collection-engine/lab/join` builds both forms, with `probe.py` for the measures, `whole.py` for the clips and `forms.py` for the sheet.

## L4, the tube out of the freeze dryer

Luca chose the storyboard on stills, `plans/animations/style/options/dryer-out-storyboards.png`. He chose row A on the sheet, asked on its clip "Shouldn’t it show the qr code of the falcon being scanned?", and chose row C on the answer. Every drawing of the scene is a drawing of `tube-dry` or of `tube-scan`, so it needs no new one.

L4 is a scene of its own. It opens on the pose L3 ends on, the tube in its rack under the shut chamber and the display reading the cold above the whole duration, with no check and no water. The chamber lifts off and leaves by the top. The tube rises out of its rack and travels to the right, where it waited in L3. The camera closes in 2.08 times on the tube, which brings it to the size and the place it has at the end of `tube-scan` and takes the freeze dryer out of the frame. A line of light sweeps the code of the tube and the check shows where `tube-scan` shows it. The freeze-drying step of the schema declares the tube as its slot `freeze_dried_container`, of role `input`, beside the freeze dryer of `freeze_dried_with`. L3 reads the code of the freeze dryer and L4 the code of the tube, which says which tube came out of a freeze dryer that holds several. The chamber stays off and the display reads the time to the end.

| Alternative on the sheet | What the scene keeps instead |
| --- | --- |
| A, L3 backwards, the chamber comes back down on the empty rack and no code is read | the reading of the code of the tube |
| B, the chamber stays off, the scene ends on the open freeze dryer and no code is read | the reading of the code of the tube |
| D, no scene of its own, `tube-dry` goes on until the tube is out and has one check at its end | the approved scene of L3 as it is |

The tube rises until its foot is 6 units above the rack and waits with its foot at (208, 126). The camera closes in where the tube waits. Above the rack the frame of `tube-scan` would hold the top plate of the rack along its bottom edge, 13.4 units under the foot of the tube. The frame the camera reaches spans 150.4 to 265.6 across and 24.3 to 139.5 down in the world of the freeze dryer, clear of the rack, which ends at 134 across, and of the base, which starts at 152 down.

The scene. `tube-dried` plays L4 on the engine of D13. Luca approved it on `plans/animations/collection/proof/tube-dried.mp4`, three loops of 5.8 s. `tube_dried` of `aps-animations/src/scenes/tube_dried.rs` composes it, and the test `tube_dried_plays_as_its_fixture` of `aps-animations/tests/fixtures.rs` holds it to the scene file `plans/animations/collection/scenes/tube-dried.toml`. That file holds 19 instances, the tube, the rack, the chamber, the base, the readings of the cold and of the time, each a `reading` that holds one instance for each of its signs, the four brackets of the scanner, its line and the check, 29 `tween` steps and one `camera` step that targets the tube. The scanner and the check are instances at 0.48 of their size, placed in the world of the freeze dryer where the camera shows them at the places they have in `tube-scan`, as in `tube-retrieve`. The style sheet shows it in the row "Tube out of the freeze dryer, four key poses".

| Beat | Seconds | Motion |
| --- | --- | --- |
| rest | 0 to 0.5 | the shut chamber, the tube in its rack |
| chamber off | 0.5 to 1.1 | gives 12 units upwards on `ARRIVE`, then leaves by the top on `GRAVITY`, 165 units up |
| tube | 0.95 to 2.05 | rises on `GLIDE` to 6 units above the rack by 1.3 s, draws back 4 units and tilts 3 degrees, travels on `GLIDE` to its place on the right as it comes down to it, and levels |
| camera | 2.15 to 2.85 | closes in 2.083333 times on the tube on `GLIDE` |
| scan | 2.9 to 4.35 | the scanner of `tube-scan` at its beats |
| check | 4.4 | pops where `tube-scan` shows it |
| seam | 5.22 to 5.62 | fades out and in |

Measures. `check` warns `OutOfBounds` four times for the scene. The chamber waits above the frame from 0.85 s on. The check from 4.45 s on and two brackets from 3.0 to 3.1 s stand inside the frame the camera shows and past 240 across, the edge of the view box, which the engine measures without the camera (`upstream/svgoat-out-of-bounds-ignores-camera.md`). `plans/animations/collection/proof/` also holds `tube-dried-contact.png`, twenty instants of the scene.

The join from L3. Luca approved it on `plans/animations/collection/proof/dryer-in-to-out.mp4`, with the strip `dryer-in-to-out.png` beside it. `tube-dry` ends and `tube-dried` opens on the same pose, the tube in its rack under the shut chamber with the whole duration on the display. The entry of `tube-dried` has `camera = 0.1`, `from = { x = 120.0, y = 120.0, zoom = 1.0 }` and a fade-out of the check of L3 over 0.2 s, the form of the entry of `label-photo`. It states a framing because the two scenes hold different instances, five readings of the time and three drops in L3 and one reading in L4. Across the switch no pixel is more than 40 of 255 apart at 720 pixels square, and none more than 1 of 255 at 240. The entry stands in `freezer-to-balance`, where the switch falls at 19.5 s.

## L5, the packet on the balance

Luca chose the storyboard on stills, row A of `plans/animations/style/options/weigh-storyboards.png`, drawn by `/mnt/nvme/scratch/luca/collection-engine/lab/weigh.py`. He chose what the display of the balance shows on `balance-reading-stills.png` and where the caps go on `cap-stills.png`, both beside it and drawn by `lab/weigh_reading.py` and `lab/caps.py`.

The scene stays close. It opens on the capped tube as L4 ends on it, at its full size with its code read, so the two scenes meet pose for pose. The vented cap is unscrewed, its ribs going round its grip, lifts off and leaves by the top of the frame. The packet rises out of the tube and the camera follows it to the balance, as `tube-scan` follows it into the tube, which takes the tube out of the frame. The packet waits above the pan while a line of light sweeps the code plate on the base of the balance. The weighing step of the schema names the balance as its instrument, in the slot `weighed_with`, and the reading is what fills it. The packet lands, the pan gives under it and comes back to rest, and the check shows at the top right. The packet stands alone on the pan, as S1 asks.

The display. It shows a paper line that lies level while the pan is empty, swings while the pan moves and lies level again once the balance holds. It reads no numerals, so F11 of the style stands as it is. The mass is the outcome of the step, `mass_kg` of the weighing procedure, which the app does not know while the scene plays. L13 shows the same display.

| Alternative on the sheets | What the scene keeps instead |
| --- | --- |
| storyboard B, a held wide shot with the tube waiting beside the balance at 0.48 of its size | the packet at its full size on the pan, and a join from L4 with no camera work |
| storyboard C, the wide shot of B with a close-in on the pan | one camera move |
| storyboard D, row A with no code read | the reading of the code of the balance, which says which instrument weighed the packet |
| display A, the mass in grams | a display with no numerals, since the scene could show a placeholder only |
| display B, a row of segments that grows with the load | a display that is no scale |
| display D, a blank display | a sign of the moment the balance holds |
| cap B, the vented cap waits beside the tube | a frame that holds the tube and the packet alone |
| cap C, the tube opens the scene with no cap | the pose L4 ends on |

The caps of the vials. The grinding vial and the extract vial keep their snap caps on the hinge, on Luca's word. A cap swings back by 150 degrees and stays beside the rim on its strap, row D of `cap-stills.png`, and that is the open pose of both vials from L6 on.

Measures of the stills, in the units of the frame. The balance is the form B2 with a code plate on its base, at the right of its two keys. In the close shot it stands at its full size, its base from 44 to 196 across and 166 to 220 down, its pan 124 wide with its top at 144, its code plate 26 wide at (164, 180), and the line of its display from 60 to 120 across at 193 down. The pan gives 6 units under the packet and rests 3 units below its empty height. The packet is 51 tall. In the world of the scene the balance stands in the view box and the tube 200 units to its right, its mouth at (320, 58) and its foot at (320, 212), the place it has in the frame L4 ends on, so neither shows in the frame of the other. The check stands at (214, 40).

The scene. `packet-weigh` plays L5 on the engine of D13. Luca approved it on `plans/animations/collection/proof/packet-weigh.mp4`, three loops of 6.35 s, with ten of its frames on `packet-weigh-contact.png` beside it. `packet_weigh` of `aps-animations/src/scenes/packet_weigh.rs` composes it, and the test `packet_weigh_plays_as_its_fixture` of `aps-animations/tests/fixtures.rs` holds it to the scene file `plans/animations/collection/scenes/packet-weigh.toml`. The view box of that file is the close shot of the balance. It opens with `camera = { target = "tube", zoom = 1.0 }`, the form of `tube-scan`, and one `camera` step targets the balance, whose asset has its anchor `focus` at (120, 120). It holds thirteen instances, the balance, its pan, the level line and the wave of its display, the tube, the packet, the cap, the four brackets of the scanner, its line and the check, and 48 `tween` steps beside the `camera` step. The assets `balance`, `balance/pan`, `balance/level` and `balance/wave` come from `export_assets.py`. The wave is one drawing of six bumps 7 units high, scaled down its height alone, and the level line is scaled the same way to nothing while the wave shows, since two `fade` steps on one instance multiply on the engine and would leave it unseen. The style sheet shows the scene in the row "Packet onto the balance, four key poses".

| Beat | Seconds | Motion |
| --- | --- | --- |
| rest | 0 to 0.5 | the capped tube with the packet in it, the pose L4 ends on |
| cap | 0.5 to 1.4 | `cap-off` turns it a fifth of a turn on its thread until 0.95 s, its five ribs going two ribs' worth round its grip while it rises 5.7 units, and lifts it straight up to 57 units over its seat by 1.2 s. From 1.05 s it goes 95 units aside on `GLIDE` and tilts 14 degrees with its right side up. From 1.2 s, where 4 units of it still show under the top edge of the frame, it goes 78 units further up on `ARRIVE` and stands 135 units up and 95 across at 1.4 s. The tube stands still |
| rise | 0.95 to 1.4 | the packet rises 131.5 units on `GLIDE`, until its foot stands 6 units above the mouth |
| travel | 1.4 to 2.45 | the packet draws back 4 units and tilts 3 degrees by 1.55 s, then travels 204 units to the left on `GLIDE`. It keeps its height and leans 3 degrees into the way until 1.91 s, where it is clear of the tube, then leans 10 degrees and comes down 78 units to a hover 14 units above the pan, and levels as it arrives |
| camera | 1.55 to 2.45 | travels the 200 units from the tube to the balance on `GLIDE`, with the packet |
| scan | 2.6 to 4.05 | the scanner of `tube-scan` at its beats, on the code plate of the balance |
| land | 4.1 to 4.8 | the packet drops onto the pan on `GRAVITY` by 4.25 s. The pan gives 6 units by 4.33 s, comes back to 1 unit by 4.55 s and rests at 3 units by 4.8 s, and the packet goes with it. The line of the display swings 7 units high, then 3, and lies level at the same instants |
| check | 4.95 | pops at (214, 40) |
| seam | 5.77 to 6.17 | fades out and in |

The cap unscrewed. Luca's words on the playlist clip of 2026-12-12, "The animation of unscrewing the cap of the falcon is still wrong", after "when the cap is unscrewed that seems to happen without the animations" on the clip of the day before. `packet-weigh` unscrews the vented cap with `cap-off` of `svgoat`, the motion that screws it on in `tube-scan` played the other way, in the 0.7 s `tube-scan` gives it. The scene file pulls the cap off with a tilt while the tube gives 3 units under the pull, and `packet_weigh_plays_as_its_fixture` lists the cap until 1.4 s, the body of the tube until 0.9 s and the five ribs as what the scene plays otherwise. `packet_weigh_unscrews_the_cap_of_the_tube` holds that the cap stays level over its seat and within its thread while its ribs go round, and that it lifts straight off. Luca approved it on 2026-12-12 on the playlist clip `freezer-to-balance-to-the-deep-freezer.mp4`, which plays it. A rib that goes behind one edge of the grip showed as a hairline across it for a frame or two of the turn, in `tube-scan` as in `packet-weigh`, which `upstream/svgoat-rib-of-a-turning-closure-streaks-across-its-face.md` holds. Luca asked for the fix on 2026-12-12, which pull request 126 of `svgoat` carries, merged the same day at `9c3e011`. The lock holds it, and the playlist shows no hairline.

The pace of the turn. Luca's words on the fourth clip of the playlist, on 2026-12-12, "there is still something odd going on with the cap unscrewing animations". The five ribs of `tube/cap` stand 36 degrees apart round a grip 35 units from its axis to its edge. A whole turn in the 0.45 s of the turning takes a rib up to 64 degrees round between two frames at 30 a second and 35 degrees at 60, further than half the way to the next rib, so the ribs seem to jump either way. `CAP_TWIST` of `aps-animations/src/scenes/mod.rs` states a fifth of a turn, the way from one rib to the second next, as the `turns` of `cap-off` here and of `cap-on` in `tube-scan`. A rib then goes 12.8 degrees at most between two frames at 30 a second, and the ribs end where they are drawn. `caps_turn_slowly_enough_to_follow_their_ribs` holds for both scenes that no rib goes 0.4 of the way to the next between two frames.

The ribs at the join. Luca's guess on the fourth clip, "possibly the first frame of the unskrewing animation does not line up with the frame of the cap ribs", and his words on the fifth, on 2026-12-12, "While in the second animation you gave me the skrewing is fixed, in the longer one you just sent me it still has the bug". The scenes before `packet-weigh` show the capped tube as the whole drawing `tube`, and `packet-weigh` shows its parts `vessel` and `cap`. Where the ribs of the two stand at other places, the ribs jump at the join, at 24.40 s of the playlist, which a clip of the scene alone cannot show. `CAP_RIDGES` of `plans/animations/style/style_sheet.py` holds the places of the ribs for every drawing of the cap, on a cylinder as wide as the band at −72, −36, 0, 36 and 72 degrees, and `turning_cap` of `plans/animations/collection/export_assets.py` draws the cap of `tube` from those parts, wherever a scene shows it. `the_capped_tube_shows_the_ribs_of_the_cap_that_turns` holds that each rib stands alike in the two drawings. On the frames of the playlist at 720 pixels, the region of the cap differs between 24.37 s and 24.40 s on 713 pixels, lines one pixel wide along its edges.

Measures, on frames of headless Chromium at 720 pixels square, counting a pixel whose channel is more than 40 of 255 apart. The first frame of the scene and a frame of `tube-scan` that holds its last pose differ in the check of `tube-scan` alone. While the packet travels no part of it stands over the left wall of the tube below the mouth. Risen and tilted, its upper corner reaches 0.05 units under the top edge of the frame. `check` warns `OutOfBounds` three times for the scene, for the tube and the cap over the whole scene and for the packet until 2.0 s, and notes `NeverVisible` for the tube and the cap. All five name instances that stand in the frame the camera shows and past 240 across, the edge of the view box, which the engine measures without the camera (`upstream/svgoat-out-of-bounds-ignores-camera.md`).

The join from L4. Luca approved it on `plans/animations/collection/proof/dried-to-weigh.mp4`, with the strip `dried-to-weigh.png` beside it. `tube-dried` ends and `packet-weigh` opens on the same pose, the capped tube at its full size with the packet in it. The entry of `packet-weigh` has `camera = 0.1`, `from = { x = 320.0, y = 120.0, zoom = 1.0 }` and a fade-out of the check of L4 over 0.2 s, the form of the entry of `tube-dried`. The framing it states is the one the scene opens on, the tube 200 units to the right of the view box. Across the switch 2 of 518,400 pixels are more than 40 of 255 apart at 720 pixels square, and none at 240, where the largest difference is 10 of 255. The engine gives no `SeamDifference` for the join. The entry stands in `freezer-to-balance`, the name Luca gave the lab playlist with the join. There the join runs from 24.18 to 24.48 s, the switch falls at 24.38 s, and `packet-weigh` ends at 30.25 s, as far as `plans/animations/collection/proof/freezer-to-balance.mp4` plays the playlist. `packet-weigh` plays in it as it does alone. Against the playlist of four scenes of `freezer-to-dryer.mp4`, built by the same engine, 27 of the first 750 frames differ, by 71 of 518,400 pixels at most, at 5.63 s. The trial playlist of the two scenes, `dried-to-weigh` in `/mnt/nvme/scratch/luca/collection-engine/lab/join/playlists.toml`, samples the lift of the cap in 7 steps where the scene alone and `freezer-to-balance` have 6, so from 0.5 to 0.7 s of the scene the cap of the approved clip of the join stands up to 0.47 units from the cap of the playlist. `weigh_join.py` beside it measures the join and writes its clip and strip, and `balance_playlist.py` checks the playlist and writes its clip.

## L6, the fraction into the grinding vial

Luca chose the storyboard on stills, row A of `plans/animations/style/options/fraction-storyboards.png`, drawn by `/mnt/nvme/scratch/luca/collection-engine/lab/fraction.py`.

The scene stays close, as L5 does. It opens on the last pose of L5, the packet alone on the pan, so the two scenes meet pose for pose. The packet leaves the pan and unfolds with the camera on it, which takes the balance out of the frame. Tweezers go into the open filter and take a piece of the dried sample out of it, and the camera follows the piece back to the balance, where the grinding vial hangs in its rack on the pan by then, its cap swung back on its hinge. The piece waits above the vial while a line of light sweeps the code of the vial. The fractioning step of the schema names the vial in its slot `fragment_placed_into`, and the reading is what fills it. The pieces go in one by one, the pan gives under each, the line of the display swings and lies level once the balance holds, and the check shows at the top right.

| Alternative on the sheet | What the scene keeps instead |
| --- | --- |
| B, held close on the balance, the packet leaves by the right edge and the rack lands on the pan in view | the sight of the open filter the pieces come from |
| C, a held wide shot, the balance at 0.74 of its size with the open filter beside it | the vial and the pieces at the size they have on the balance of L5 |
| D, row B with no code read | the reading of the code of the vial, which says which vial took the fraction |

Measures of the stills, in the units of the frame. The balance stands where L5 has it. The rack is 108 wide and 84 tall, its lower plate 8 thick on the pan and its upper plate 9 thick with its top at 60 while the pan is empty. The vial is drawn at 0.62 of its drawing and hangs by its rim on the upper plate, its foot 12 units above the pan at (120, 132), its cap swung back by 150 degrees. Its code is 24 units square at (108, 108) of the drawing of the vial, 12 units lower than on `lab-open-point-stills.png`, which puts it 14.9 units square from 71.2 down in the frame, under the upper plate, which ends at 69. Three pieces go into the vial, 14 to 20 units large in its drawing, the amount Luca chose on still F3 of `plans/animations/style/options/mill-sample-amounts.png`. In the empty vial they lie inside its wall as the balance draws it, 8 units of the frame thick, which is 12.9 units of the drawing of the vial. The tweezers are 74 long and lean 56 degrees to the left above the vial, since the swung cap takes the right. The pan rests 3 units low and gives 6 under a piece. The stills draw the open filter at the full size of its drawing, 136 wide, and 200 units to the right of the balance.

The size of the open filter. Luca chose it on stills, row A of `plans/animations/style/options/fraction-filter-size-stills.png`, drawn by `lab/fraction_size.py`, where every thing keeps one size in the world of the scene. The folded packet of L5 is the filter at 0.6375 of its drawing, so at the size of the balance it unfolds to a filter 86.7 wide. The camera closes in 1.5686 times while the packet unfolds, which shows the filter 136 wide and the pieces in it 13 to 20 units large, and it pulls back to the size of L5 while it follows the piece to the balance. Halfway it stands at 1.25 times. A piece has the size it has in the vial, 0.62 of its drawing and 8 to 13 units large at the size of L5, between the tweezers too, where the storyboard sheet draws it larger. Row B of the sheet keeps the distance of L5 all along, and the scene keeps instead the size of the pieces where the tweezers take them. On Luca's word the pieces lie low inside the open filter, behind its front wall, with their top edges 3 units over its front rim, and the tweezers go inside the filter to take them.

The scene. `fraction-weigh` plays L6 on the engine of D13. Luca approved it on 2026-12-12 with `packet-return` on `plans/animations/collection/proof/packet-return-l5-to-l7.mp4`, which plays the playlist from 24.4 s to 56.3 s, `packet-weigh` to `balls-drop`. `fraction_weigh` of `aps-animations/src/scenes/fraction_weigh.rs` composes it, and the test `fraction_weigh_plays_as_its_fixture` of `aps-animations/tests/fixtures.rs` holds it to the scene file `plans/animations/collection/scenes/fraction-weigh.toml`. The view box of that file is the close shot of the balance, which it opens on. Three `camera` steps move the camera. Two target `between`, an instance of the drawing `frame` whose middle stands between the open filter and the tube, and one targets the balance. It holds 22 instances, the balance, its pan, the level line and the wave of its display, the tube, the filter, the three pieces of the fraction, the three pieces of the rest, `between`, the tweezers, the rack, the vial, the four brackets of the scanner, its line and the check, and 136 `tween` steps, five `contain` steps, five `release` steps and one `fade` step beside the three `camera` steps. The assets `pan-rack`, `grinding-vial`, `tweezers` and `sample-piece-0` to `sample-piece-2` come from `export_assets.py`. The vial is `inside` the rack, so the rack, the vial and the settled pieces give with the pan on one track. Every piece is `inside` the filter, 9.2 to 15.2 units under its mouth and at 0.9725 of its drawing against the filter, the size it has in the vial. The filter holds what is inside it on its part `mouth`, behind its front wall, so the pieces fold flat with the packet. A `release` step frees a piece of the fraction from the filter as the tweezers take it, and a `contain` step puts it inside the vial at the instant of its drop, where it falls in the units of the vial. The pieces of the rest stay in the filter. The test `fraction_weigh_takes_the_pieces_out_of_the_filter_into_the_vial` holds the pieces stated inside the filter and ending inside the vial where `balls-drop` opens with them, at the same size. The rack starts unseen and the `fade` step shows it, with what it holds, from 2.0 s to 2.1 s, while the camera is on the filter. The packet is the asset `folding-filter` at 0.6375 of its drawing with every panel folded, and it unfolds as the wrap played backwards. The style sheet shows the scene in the row "Fraction into the grinding vial, four key poses", held at 4.0 s, 4.85 s, 6.45 s and 11.5 s.

In the world of the scene the balance stands in the view box, the open filter 123 units to its right with its middle at (243, 128), and the open tube right of the filter with its mouth at (320, 58). The tips of the tweezers wait at (262, −8) before the first piece, above the frame the camera shows then, and at (262, 24) between the drops, past the right edge of the view box.

| Beat | Seconds | Motion |
| --- | --- | --- |
| rest | 0 to 0.4 | the packet alone on the pan, the pose L5 ends on |
| lift | 0.4 to 0.85 | the packet lifts 14 units by 0.7 s, then draws back 4 units and tilts 3 degrees. The pan, freed at 0.5 s, comes up 4 units by 0.58 s, falls back to 2.5 by 0.8 s and holds at its empty height, 3 units up, by 1.05 s. The line of the display swings from 0.5 s |
| carry | 0.85 to 1.75 | the packet travels 123 units to the right and 35.8 down on `GLIDE`, leans 10 degrees into the way until 1.3 s and levels as it arrives. The camera travels with it, 154 units across and 8 down, onto `between` |
| unfold | 1.85 to 3.75 | the wrap played backwards. The right side opens from 1.9 s, the left side from 2.35 s, the band from 2.8 s and the top from 3.25 s, each over 0.5 s. The camera closes in 1.5686 times on `GLIDE` until 3.7 s. The three pieces lie inside the filter, flat with its mouth, and open with it from 3.45 s, their top edges over the front rim |
| rack | 2.0 to 2.1 | outside the frame the rack shows on the pan with the vial, and the pan comes down to where it rests under a load |
| pick | 3.5 to 4.3 | the tips of the tweezers glide to 16 units above where they take the first piece by 3.8 s, leaning 14 degrees and open 1.35 times. There two `contain` steps put the tweezers inside the filter and the first piece over them, so the filter draws both behind its front wall and the piece over the tips. The tips go down behind the front wall by 3.95 s, close on the piece by 4.07 s and lift it 16 units from 4.1 s, over the front rim. At 4.3 s two `release` steps free the tweezers and the piece of the filter |
| return | 4.3 to 5.55 | the camera pulls back to the size of L5 and returns to the balance by 5.3 s on `GLIDE`. The tips travel 128.8 units to the left on `GLIDE`. They hold their height until 4.55 s, rise to 14 units down by 5.15 s, which clears the swung cap, and come down to (118, 38.7), above the mouth of the vial. The tweezers turn to −14 degrees by 4.8 s and to −56 degrees as they arrive, and the piece goes with the tips |
| scan | 5.6 to 7.05 | the scanner of `tube-scan` at its beats, on the code of the vial, its line 0.73 times as long as on the freezer |
| drops | 7.15, 8.6 and 10.05 | the tweezers open over 0.1 s and the piece falls on `GRAVITY` from 0.03 s to 0.31 s after the drop, to its place in the vial. The pan gives 3 units by 0.08 s after the landing, comes back 2 units past where it rests by 0.3 s and rests by 0.55 s. The line of the display swings each time. From 0.15 s to 0.6 s after the drop the tweezers leave over the cap to (262, 24), where the next piece reaches them outside the frame 0.85 s before its drop. They close on it and come back the same way over 0.5 s |
| check | 11.0 | pops at (214, 40) |
| seam | 11.82 to 12.22 | fades out and in |

Measures, on frames of headless Chromium at 720 pixels square, counting a pixel whose channel is more than 40 of 255 apart. The first frame of the scene and a frame of `packet-weigh` that holds its last pose differ in the check of `packet-weigh` and in 349 pixels along the edges and the lines of the packet, which `packet-weigh` draws as the one drawing `packet` and this scene as the folded panels of `folding-filter`. At twelve times the size the two packets span the same box, 103.4 to 136.5 across and 96.0 to 146.9 down. The balance shows at the left edge of the frame while the camera closes in on `between`, until it closes in more than 1.54 times. While the tweezers wait between the drops no pixel past 200 across and above 60 down is dark or green. `check` warns `OutOfBounds` fifteen times for the scene, for the tube, for the filter from 1.30 s, for each piece of the rest, and for the tweezers and each piece of the fraction once for every span they are held or free in, a piece until it nears the vial. All fifteen name instances that reach past 240 across, the edge of the view box, which the engine measures without the camera (`upstream/svgoat-out-of-bounds-ignores-camera.md`).

Luca approved these with the clip, each a choice the storyboard does not make.

1. The held piece is drawn over the tips of the tweezers, inside the filter and on the way to the vial, so it shows whole, as on the storyboard.
2. The pieces lie inside the filter behind its front wall, fold flat with its mouth and show their top edges over the front rim once it opens.
3. The second and the third piece reach the tweezers outside the frame.
4. The packet leans about a point 14 units above its middle.
5. The tips and their height run on separate tracks, so the carry is one arc over the swung cap.
6. The pan springs 4 units up when the packet leaves it and the line of the display swings then too.
7. The key poses of the sheet row stand at 4.0 s, 4.85 s, 6.45 s and 11.5 s.

The join from L5. Luca chose it on `plans/animations/collection/proof/weigh-to-fraction-forms.mp4`, form B of the sheet `weigh-to-fraction-forms.png` beside it, and `weigh-to-fraction-dissolve.mp4` plays the two scenes whole with it. `packet-weigh` ends and `fraction-weigh` opens on the same pose, the packet alone on the pan, drawn by `packet` in the one and by the folded panels of `folding-filter` in the other, whose edges and fold lines stand a fraction of a pixel apart. The check of L5 fades out over 0.2 s. Then `fraction-weigh` fades in over the held pose from 0 to 0.1 s and `balance`, `level`, `packet`, `pan` and `wave` of L5 fade out under it from 0.1 to 0.2 s, both linear. The entry of `fraction-weigh` has `camera = 0.2`, `to = { x = 120.0, y = 120.0, zoom = 1.0 }`, the `fade-out` of the check and a `dissolve` with those two fades. The join lasts 0.4 s with the switch at its end and builds with no warning. Check aside, no pixel is more than 40 of 255 apart from one frame to the next at 60 frames per second, and none across the switch. The largest difference is 40 of 255 at 720 pixels square and 28 at 240, over the six frames of the fade in. `packet-weigh` plays in the join as it does alone. `fraction-weigh` differs from the scene alone at two of fifteen instants, by 285 of 518,400 pixels at 3.6 s and by 133 at 4.85 s, where the playlist samples its eased steps on another grid. The trial playlists `weigh-to-fraction-dissolve` and `weigh-to-fraction-held` stand in `/mnt/nvme/scratch/luca/collection-engine/lab/join/playlists.toml`, and `fraction_join.py` beside it measures both forms and writes the sheet and the clips.

The entry stands in `freezer-to-balance`, on Luca's word. There the join runs from 30.25 to 30.65 s, the switch falls at 30.65 s, and `plans/animations/collection/proof/freezer-to-balance-with-fraction.mp4` plays the playlist once as far as the end of L6, at 42.47 s. The join builds with no warning, and `site-to-box` and `site-to-box-labelled` come out byte for byte as they do without the entry. Across the switch no pixel is more than 40 of 255 apart at 720 pixels square, and at 240 the largest difference is 1 of 255. Against the playlist of five scenes of `freezer-to-balance.mp4`, built by the same engine, 34 of the first 938 frames differ, by 85 of 518,400 pixels at most, at 21.9 s. Against the clip of the join 24 of 550 frames differ, by 414 pixels at most, at 4.75 s of `fraction-weigh`, while the camera returns to the balance. `fraction_playlist.py` beside the trial playlists checks the playlist and writes its clip.

| Alternative on the sheet | What the join keeps instead |
| --- | --- |
| A, the scenes switch on the held pose over 0.3 s, with `camera = 0.1` and `from = { x = 120.0, y = 120.0, zoom = 1.0 }`, the form of the entries of `tube-dried` and `packet-weigh`, played whole in `weigh-to-fraction-held.mp4` | a packet that changes over the 0.2 s of the two fades. In form A 349 pixels along its edges and lines are more than 40 of 255 apart in the one frame of the switch at 720 pixels square, and 2 pixels at 240, where the largest difference is 161 of 255 |

## The rest of the packet back into the Falcon tube, between L6 and L7

Luca chose the storyboard on stills on 2026-12-12, row B of `plans/animations/style/options/rest-of-packet-storyboards.png`, drawn by `/mnt/nvme/scratch/luca/collection-engine/lab/rest.py`. The open filter of L6 holds more dried sample than the three pieces of the fraction, and what stays in it is the rest. After the check of L6 the camera goes back to the rest in the open filter, the filter folds up with it into the packet, the packet goes back into the Falcon tube, the cap goes on and the check shows. It is a scene of its own between L6 and L7.

| Alternative on the sheet | What the scene keeps instead |
| --- | --- |
| A, the rest stays in the open filter outside the frame and no scene shows it | where the rest of the dried sample goes |
| C, B carried on until the tube lies in its shut box, as L2 played backwards | a scene that ends with the tube, which L7 does not follow |
| D, the filter folds up with the rest and drops into a pedal bin | the rest kept in the tube |

What the storyboard leaves open, each settled by Luca on 2026-12-12 through `ask`.

1. Where the tube stands while L6 unfolds the filter. `packet-weigh` leaves it open beside the balance with its mouth at (320, 58). Luca chose "Tube stays, filter unfolds to its left". The tube stays where L5 leaves it, `fraction-weigh` draws it there and carries and unfolds the packet to its left, so both show while the camera is on the filter.
2. How the scene joins L7, which opens on the vial in its rack on the pan. Luca chose "Camera glides back at the join". The scene ends on the capped tube with its check, and the entry of `balls-drop` glides the camera back to the vial over 0.7 s, as `tube-retrieve` is entered.
3. Which cap goes on. Luca chose "The vented cap, back from the top". The vented cap that left by the top of the frame in L5 comes back down the way it left and screws on, `cap-off` played backwards.
4. The name of the scene. Luca chose `packet-return`.
5. How the camera frames the open filter beside the tube, on stills of `plans/animations/style/options/filter-beside-tube.png` drawn by `/mnt/nvme/scratch/luca/collection-engine/lab/tube_place.py`. Luca chose row B, "Camera 1.57 between filter and tube". The open filter stands with its middle at (243, 128) and the camera closes in 1/0.6375 times on a point between the filter and the tube, about x 274, so the balance leaves the frame and the foot of the tube is cut by the bottom edge.

The world the scene shares with L6. The balance stands in the view box as in L5 and L6. The open filter stands at 0.6375 of its drawing with its mouth at (243, 96.125) and its middle at (243, 128), 47 units right of the right edge of the balance. The tube stands open where L5 leaves it, at its full size with its mouth at (320, 58), and the vented cap waits where L5 sends it, 95 units across and 135 up from its seat, turned by −14 degrees. The camera frames the open filter on the instance `between` of the drawing `frame`, placed at (154, 8) so its middle stands at (274, 128), the form of `above` in `extract-store`. The packet stands in the tube with the mouth of the filter at (320, 110.825), 36.5 units under where it stands on the loaded pan of L6, the depth `packet` has in the tube in L5.

What every instance does in each part of the run, the state table the scene and its two joins are built from.

| Instance | As L6 ends | In `packet-return` | As L7 opens |
| --- | --- | --- | --- |
| `balance`, `pan`, `level`, `wave` | loaded, the line level | still | fade out under `balls-drop` |
| `rack`, `vial` and the three pieces in it | in the rack on the pan, the cap swung back | still | as L7 draws them |
| `filter` | open at (243, 128) | folds, travels to the tube, goes in | outside the frame |
| `rest-0`, `rest-1`, `rest-2` | lying in the open filter | fold flat with the mouth and go with the filter | outside the frame |
| `tube` | open, mouth at (320, 58) | takes the packet and its cap | outside the frame |
| `cap` | waiting above the frame | comes back and screws on | outside the frame |
| `tweezers` | waiting at (262, 24), outside the frame | not drawn | not drawn |
| `scanner` | idle | not drawn | not drawn |
| `between` | the point the camera closes in on | the point the camera closes in on | fades out with the balance |
| `check` | popped, fades before the switch | pops at (414, 40) | fades before the camera moves |

| Beat | Seconds | Motion |
| --- | --- | --- |
| rest | 0 to 0.4 | the pose L6 ends on, the camera on the balance at the size of L5 with the vial and its three pieces in the rack on the pan |
| camera | 0.4 to 1.4 | travels 154 units across and 8 down onto `between` on `GLIDE` and closes in 1.5686 times, the frame of row B |
| fold | 1.5 to 3.35 | the wrap of `leaf-wrap`, its four folds starting at 1.5 s, 1.95 s, 2.4 s and 2.85 s, the unfold of L6 played forwards. The top folds down from 1.5 s and the three pieces of the rest fold flat with the mouth by 1.7 s, then the band, the left side and the right side |
| draw back | 3.45 to 3.6 | the packet draws back 4 units to the left and tilts 3 degrees, as in L6 |
| camera | 3.45 to 4.15 | pulls back to the size of L5 onto `tube` on `GLIDE`, the frame L5 opens on |
| rise | 3.6 to 4.1 | the packet rises 116.8 units on `GLIDE`, until its foot stands 6 units above the mouth of the tube |
| travel | 3.85 to 4.5 | the packet travels 81 units to the right on `GLIDE`, leans 10 degrees into the way until 4.175 s and levels as it arrives over the mouth. Its foot clears the mouth before its right edge reaches the left wall of the tube |
| in | 4.5 | a `contain` step puts the filter inside the tube, so the tube draws it behind its front wall |
| sink | 4.55 to 5.0 | the packet goes 131.5 units down into the tube on `GLIDE`, the rise of L5 played backwards |
| cap | 4.55 to 5.6 | the cap of L5 played backwards. From 4.55 s it comes 78 units down on `ARRIVE` played backwards, `bezier(0.64,0,0.78,0)`, until 4.75 s, and goes 95 units to the left on `GLIDE` while it turns back the 14 degrees, until 4.9 s. From 4.9 s `cap-on` takes it over its seat in 0.25 s and turns it a fifth of a turn while it comes down onto its seat. `cap-on` moves a cap from where it stands as it starts, so it starts once the cap has stopped |
| check | 5.7 | pops at (414, 40), where the check of L5 stands in the frame of the tube |
| seam | 6.52 to 6.92 | fades out and in |

The join from L6. The entry of `packet-return` takes the form of the entry of `tube-dried`, with `camera = 0.1`, `from = { x = 120.0, y = 120.0, zoom = 1.0 }` and a fade-out of the check of L6 over 0.2 s. Both scenes hold the same pose in that frame, the tweezers of L6 waiting outside it.

The join into L7. The entry of `balls-drop` glides the camera from the tube back to the vial, `to = { x = 120.0, y = 120.0, zoom = 1.0 }` over 0.7 s on `GLIDE`, after the check of `packet-return` fades over 0.2 s, the form of the entry of `tube-retrieve`. Over the last 0.2 s of the move `balls-drop` fades in from 500 to 600 ms and `balance`, `between`, `level`, `pan`, `rack` and `wave` fade out under it from 600 to 700 ms, both linear. `between` draws nothing and fades with them so no instance is left in the frame at the switch.

What `fraction-weigh` takes on for the scene, which Luca approved with it.

1. The filter unfolds with its middle at (243, 128). The carry takes the packet 123 units across and 35.8 down, and the camera travels with it onto `between`, 154 across and 8 down, then closes in on `between`.
2. The open tube stands at its full size with its mouth at (320, 58) from the start of the scene. It stays outside the frame of the balance, whose right edge stands at 240.
3. The three pieces of the rest lie in the filter among the three of the fraction, under its mouth and behind its front wall with their top edges over the front rim, as the pieces of the fraction lie. The storyboard draws them at (101, 94), (124, 95) and (145, 91) of the drawing of the filter, the corners of their drawings, and the scene places them by `lies` the way `TAKES` places the pieces of the fraction. They open with the mouth at 3.45 s and stay in the filter.
4. The tweezers wait above the filter before the first piece at (262, −8), 19 units right of its middle as in the approved clip, so they come down left of the tube. Between the drops they wait at (262, 24), outside the frame of the balance.
5. The balance shows at the left edge of the frame while the camera closes in, until it closes in more than 1.54 times.

The scene. `packet-return` plays the storyboard on the engine of D13, composed by `packet_return` of `aps-animations/src/scenes/packet_return.rs` in 6.52 s. Luca approved it on 2026-12-12 on `plans/animations/collection/proof/packet-return-l5-to-l7.mp4`, which plays the playlist from 24.4 s to 56.3 s, `packet-weigh` to `balls-drop`. The open filter, its place, the pieces of the rest and `between` live in `aps-animations/src/scenes/filter.rs`, shared with `fraction-weigh`, and the tube beside the balance and its cap in `balance.rs`, shared with `packet-weigh`. It has no scene file, since it folds the filter with `unfold` of `aps-animations`, which the standard registry lacks. `freezer-to-balance` of `aps-animations/src/playlists.rs` plays it between `fraction-weigh` and `balls-drop`, and `playlists.toml` ends its `freezer-to-balance` on `fraction-weigh`.

The tests of `aps-animations/tests/fixtures.rs` hold these.

| Test | What it holds |
| --- | --- |
| `fraction_weigh_unfolds_the_filter_left_of_the_open_tube` | the tube stands where `packet-weigh` leaves it, the open filter left of it, and the closed-in frame shows both across |
| `fraction_weigh_brings_the_tweezers_down_left_of_the_tube` | the tweezers never stand over the tube while they come down to the first piece |
| `fraction_weigh_plays_as_its_fixture` | the scene plays as its scene file |
| `packet_return_opens_as_fraction_weigh_ends` | the two scenes meet pose for pose, the tweezers and the scanner left out outside the frame |
| `packet_return_folds_the_filter_in_the_frame_it_unfolds_in` | the camera of the fold is the camera of the unfold of L6 |
| `packet_return_lifts_the_packet_clear_of_the_tube` | the box of the drawing of the filter stays off the tube until the tube takes the packet in |
| `packet_return_ends_with_the_rest_in_the_capped_tube` | the rest ends in the filter inside the tube, as deep as the packet of L5 comes out of it, the cap on its seat and the camera on the frame L5 opens on |

## The insect, from L5 on

The playlist `freezer_to_balance` takes a `Sample` and hands it to every scene that shows the sample. The insect is dried, the state `dried` of its drawing `insect`. It is weighed alone on the pan in L5 and goes whole into the grinding vial, both on Luca's word. `insect-place` stands in for L6 and for the return of the packet, since nothing of the insect goes back into its tube. Tweezers take the insect off the pan, the rack with the vial shows on the pan, the scanner reads the code of the vial, and the tweezers drop the insect into it. `insect_place` of `aps-animations/src/scenes/insect_place.rs` composes it. Luca approved the scenes with the insect on their clips, from the freeze dryer to the extract.

From L7 on the scenes are those of the plant with the insect in the vial. The balls rest on it, the mill breaks it up, and its powder and its extract are `bark`, since Luca wants nothing of an insect green. The insect gives 1.4 times the powder of the pieces, so what a scene reads from the end of the one before it, the balls, the grains, the share of powder in the ethanol and the pellet, is stated for each sample.

## L7, the three steel balls

Luca chose the storyboard on stills, row A of `plans/animations/style/options/balls-storyboards.png`, drawn by `/mnt/nvme/scratch/luca/collection-engine/lab/balls.py`. The scene `balls-drop` plays it, and Luca approved it on `plans/animations/collection/proof/balls-drop-pose-of-rest.mp4` on 2026-12-10.

The scene opens on the pose L6 ends on, the open vial with its three pieces hanging in its rack on the pan. The camera closes in on the vial until it shows at the size of its drawing, which takes the base of the balance out of the frame and leaves the pan along its bottom edge. Three steel balls wait in a row above the mouth, so the count of the step shows with no numeral, and drop in one after the other. They come to rest in the foot of the vial with the pieces over them. The cap swings shut on its hinge and the check shows at the top right. L7 has no procedure kind of its own in the schema, as L4 has none, and it ends with a check as `tube-dried` does.

| Alternative on the sheet | What the scene keeps instead |
| --- | --- |
| B, the shot of L6 held with the whole balance in the frame, the balls coming from above the frame and the pan giving under each | balls 12 units across where row B has them 7.4, and a display that stays still, since the step weighs no ball |
| C, close as A, tweezers bringing each ball as they brought the pieces of L6 | the three balls in the frame at once |
| D, the rack with the vial leaving the balance first and the camera following it | the vial on the balance, which leaves its way to the mill to L8 |

Measures of the stills, in the units of the frame. The close shot shows the vial at the size of its drawing, 1.613 times the size it has on the balance of L5, its foot at (120, 206), with the lower plate of the rack from 212 down and the pan from 225 down. A ball is 12 units across. The balls rest in the foot of the vial at (120, 188), (113.5, 175.5) and (126.5, 174.5) of its drawing and the pieces lie over them. A falling ball shows under the code of the vial, since the upper plate of the rack and the code cover the vial from 90 to 132 of its drawing. The row of waiting balls stands 18 units apart above the mouth, the lowest 20 units over it.

Luca's answers of 2026-12-07 to two questions the storyboard leaves open, asked through Telegram.

| Question | Answer |
| --- | --- |
| What the pieces of the dried sample do when a ball lands in the vial | "The pieces hop and settle over the balls" |
| Whether the pan gives under each ball in the close shot | "The pan gives under each ball", on the beats of L6, with the display out of the frame |

The scene. `balls-drop` plays L7 on the engine of D13. `plans/animations/collection/proof/balls-drop-pose-of-rest.mp4` plays three loops of 6.6 s, with four of its frames on `pose-of-rest-frames.png` beside it. `balls_drop` of `aps-animations/src/scenes/balls_drop.rs` composes it, and the test `balls_drop_plays_as_its_fixture` of `aps-animations/tests/fixtures.rs` holds it to the scene file `plans/animations/collection/scenes/balls-drop.toml`. The view box of that file is the close shot of the balance, which it opens on, and one `camera` step targets the vial, whose asset `grinding-vial/body` has its anchor `focus` at (120, 120), the middle of its drawing. Once the camera has closed in, every place of the drawing of the vial stands at the same place of the frame. The file holds sixteen instances, the balance, its pan, the level line and the wave of its display, the rack, the vial, three balls, three pieces, the strap as it lies and as it bends, the cap and the check, and 79 `tween` steps and one `cross-fade` step beside the `camera` step. The assets `grinding-vial`, with the parts `body`, `strap` and `cap`, and `steel-ball` come from `export_assets.py`, the first from the parts of the drawing of `grinding-vial`, which L6 keeps whole. The vial, the two straps and the cap are `inside` the rack, and the balls and the pieces are `inside` the vial with the balls drawn first, so all give with the pan on one track. The check stands at (178.28, 32.08) of the world at 0.62 of its size, where the close shot shows it at (214, 40) at its size. The style sheet shows the scene in the row "Three steel balls into the grinding vial, four key poses", held at 1.55 s, 1.98 s, 3.8 s and 5.7 s.

The pose of rest. The balls and the pieces lie where the bodies of the grind of L8 rest, so that the grind opens on the pose this scene and `vial-clamp` end on with nothing moving. Luca chose it on 2026-12-10. A body rests on its outline widened by half its stroke. A ball is drawn over a paper outline of 2 units, which Luca chose on 2026-12-12 on `plans/animations/style/options/steel-ball-border.png`, and a piece over one of 5 units, so two balls rest 2 units apart and a ball rests 1 unit off the walls. `/mnt/nvme/scratch/luca/collection-engine/pilot/src/bin/rest_pose.rs` reads the pose in a vial at 0.62 of its drawing that states `Mechanics` with the inside of its wall as its `inside`, shut by its cap, on runs of 30 s, each released on the pose the run before it ends on. The balls rest at (120.0, 189.35), (115.78, 176.12) and (126.89, 167.76) of the drawing of the vial. Over one ball, with the ball held where it rests, the pieces rest at (110.11, 169.86) turned −38.6°, (103.15, 151.58) turned 17.7° and (123.33, 145.97) turned −5.4°. Over two they rest at (123.55, 156.51) turned 1.9°, (100.81, 144.29) turned 17.7° and (124.28, 141.53) turned 0.6°, and over three at (115.09, 151.68) turned 42.4°, (98.48, 137.35) turned 8.7° and (122.46, 146.79) turned −3.0°. Released again on that pose, no body moves more than 0.31 units of the drawing in 3 s, and the bodies come back to it after the vial goes 1 unit up and down. The pieces hop and turn from one pose to the next, the `hop` of `aps-animations/src/motions.rs` taking the degrees as `turn`. Where the pieces lie in the empty vial, the pose `fraction-weigh` ends on, stays. The test `balls_drop_ends_with_the_balls_apart` holds the balls at least 13.5 units of the drawing apart from middle to middle. Luca approved the pose with a paper outline of 5 units round the balls in both scenes on 2026-12-10, on `balls-drop-pose-of-rest.mp4` and `vial-clamp-pose-of-rest.mp4` of `plans/animations/collection/proof`.

| Beat | Seconds | Motion |
| --- | --- | --- |
| rest | 0 to 0.4 | the open vial with its three pieces in its rack on the pan, the pose L6 ends on without its check |
| close | 0.4 to 1.3 | the camera closes in 1.613 times on `GLIDE`, onto (120, 81.68) of the world |
| row | 0.9 to 1.4 | the three balls come down 76 units together on `GLIDE`, from above the frame to (118, 50), (118, 32) and (118, 14) of the drawing of the vial |
| drops | 1.7, 2.6 and 3.5 | the lowest ball of the row falls on `GRAVITY` over 0.34 s, straight to its place in the foot, and the balls above it keep their height. The pan gives 3 units by 0.08 s after the landing, comes back 2 units past where it rests by 0.3 s and rests by 0.55 s, and the balls that wait hang still over it. The landing tosses the three pieces 4, 3 and 2 units up by 0.12 s on `ARRIVE`, low enough that the two upper ones stay in sight under the code of the vial, and they come down on `GRAVITY` by 0.34 s to where they lie over that many balls, at least 3.9 units of the drawing of the vial from one another so that no outline cuts into a piece |
| cap | 4.5 to 4.85 | the cap turns 150 degrees about its hinge at (162, 70) on `GRAVITY`. From 4.7 s the strap that lies fades out and the strap that bends fades in, both linear. The pan dips 2 units under the snap by 4.93 s and is back by 5.25 s |
| check | 5.2 | pops at (214, 40) of the frame |
| seam | 6.02 to 6.42 | fades out and in |

Measures, on frames of headless Chromium at 720 pixels square, counting a pixel whose channel is more than 40 of 255 apart. The last pose of `fraction-weigh` and the first frame of this scene differ outside the check of L6 in 1,403 pixels, along the edges of the vial, its cap, its strap and the pieces. The left wall of the vial stands at 307.42 pixels across in L6 and at 307.46 in this scene. The cap touches the top edge of the frame on three frames, from 4.70 s to 4.77 s, and its far corner passes 9.6 units above that edge. `check` warns `OutOfBounds` four times for the scene, for each ball until it nears its place in the row and for the cap at 4.75 s. No playlist holds the scene.

Choices the storyboard and the two answers do not make, which wait for Luca's word with the clip.

1. The three balls come down together from above the frame while the camera settles.
2. Each ball drops from its own place in the row, as the first two stills have it, and the balls above it stay where they are.
3. The balls that wait hang still while the pan gives under them.
4. A ball falls behind the pieces, which hop when it lands and never while it passes.
5. The strap is two drawings, the one of L6 and the one of the last still, and the second takes over during the last 0.15 s of the swing.
6. The pan dips 2 units under the snap of the cap.
7. The cap passes above the top of the frame for three frames of its swing.
8. The lines of the display lie still all along, out of the frame from 1.3 s.
9. The key poses of the sheet row stand at 1.55 s, 1.98 s, 3.8 s and 5.7 s.

The join from L6. Luca chose it on `plans/animations/collection/proof/fraction-to-balls-forms.mp4`, form B of the sheet `fraction-to-balls-forms.png` beside it, and `fraction-to-balls-dissolve.mp4` plays the two scenes whole with it. `fraction-weigh` ends and `balls-drop` opens on the same pose, the balance, the rack and the open vial with its pieces, whose edges stand a fraction of a pixel apart in the two scenes. The check of L6 fades out over 0.2 s. Then `balls-drop` fades in over the held pose from 0 to 0.1 s and `balance`, `level`, `pan`, `rack` and `wave` of L6 fade out under it from 0.1 to 0.2 s, both linear. The entry of `balls-drop` has `camera = 0.2`, `to = { x = 120.0, y = 120.0, zoom = 1.0 }` and that `dissolve`, and the scene opens 0.4 s after L6 ends. The check aside, no pixel is more than 40 of 255 apart from one frame to the next at 720 pixels square, where the largest step is 17 of 255, and 6 at 240. `balls-drop` plays in the join as it plays alone, 1 pixel apart at most in 17 instants.

The entry stands in `freezer-to-balance`, on Luca's word. There the join runs from 42.47 to 42.87 s, the switch falls at 42.87 s, and the playlist lasts 48.89 s, which `plans/animations/collection/proof/freezer-to-balance-with-balls.mp4` plays once. `site-to-box` and `site-to-box-labelled` come out byte for byte as they do without the entry. Across the switch no pixel is more than 40 of 255 apart at 720 pixels square, and at 240 the largest difference is 1 of 255. Against the playlist of six scenes of `freezer-to-balance-with-fraction.mp4`, built by the same engine, 59 of the first 1,310 frames differ, by 465 of 518,400 pixels at most, at 11.93 s. Against the clip of the join 24 of 558 frames differ, by 290 pixels at most, at 3.6 s of `fraction-weigh`. Two renders of one build are equal pixel for pixel at the two instants tried, 5.37 and 11.93 s, so those differences lie between the builds. `balls_playlist.py` and `balls_tail.py` beside the trial playlists check the playlist and write its clip.

The join builds with `warning[StillOnScreen]` on the `tweezers` of `fraction-weigh`, which paint nothing in the frame. Their bounding box crosses its top right corner and the engine tests that box, as `upstream/svgoat-still-on-screen-tests-bounding-box.md` shows on two scenes of one bar and one disc.

| Alternative on the sheet | What the join keeps instead |
| --- | --- |
| A, the scenes switch on the held pose over 0.3 s, with `camera = 0.1` and `from = { x = 120.0, y = 120.0, zoom = 1.0 }`, played whole in `fraction-to-balls-held.mp4` | edges of the vial that change over the 0.2 s of the two fades. In form A 1,390 pixels along them are more than 40 of 255 apart in the one frame of the switch at 720 pixels square, 93 at most, and none at 240, where the largest difference is 22 of 255 |

## L8, the dry grind

Luca chose the storyboard on stills, row D of `plans/animations/style/options/mill-storyboards.png`, and the points it leaves open on `mill-point-stills.png`, `mill-chosen.png` and `mill-sample-amounts.png` beside it, all drawn by `/mnt/nvme/scratch/luca/collection-engine/lab/mill.py`. He answered each through Telegram on 2026-12-09.

The scene opens on the pose L7 ends on, close on the shut vial in its rack on the pan. The camera draws back to the size of L5 while the vial rises out of its rack, and follows the vial to the mill, whose hood is away. A line of light sweeps the code plate of the mill while the vial waits over its seat, as L3 and L5 read the code of their instrument. The vial comes down into the rack that the mill keeps on its plate, a bar comes down from above the frame onto the cap along the posts of the rack, and the hood comes down onto the base. The camera closes in on the vial until it shows at the size of its drawing, the plate shakes up and down, the balls fly the length of the vial and the pieces break into chips and then into powder. The powder comes to rest in the foot of the vial and the check shows beside the vial, inside the rack.

| Point | Luca's choice | Alternatives on the sheets |
| --- | --- | --- |
| the storyboard | D, the camera draws back, the code of the mill is read, the camera closes in while the mill shakes | A, the whole mill held in the frame. B, as D with no code read. C, as close as L7 ends throughout |
| P, what holds the vial on the plate | P3, the rack of two plates and a bar on the cap | P1, the rack alone. P2, a socket under the foot and a bar on posts of its own |
| Q, the seats of the plate | Q1, one seat | Q2, two seats with one empty. Q3, two seats with a counterweight vial |
| R, how the hood opens | R1, it lifts straight off, as the chamber of L3 | R2, it swings back on a hinge |
| S, how the mill shakes | S1, up and down | S2, from side to side |
| T, what travels from the balance | T1, the vial alone | T2, the rack with the vial in it |
| E, where the check shows | E1, close, beside the vial at (170, 160) of the frame | E2, close, at (214, 40) over the corner of the hood. E3, at (214, 40) once the camera has drawn back to the whole mill |
| F, how much sample goes into the vial | F3, three pieces 1.7 times as large as the drawings `sample-piece-0` to `sample-piece-2` | F1, those drawings as they are. F2, 1.4 times as large. F4, six pieces |

The amount of the sample. On Luca's word the scene keeps one amount of sample from the pieces to the powder, and F3 sets it so the powder shows. The stills hold it by measure. The twelve chips are each a quarter of a piece, and the powder covers the area of the three pieces over 0.82, the packing of the grains of the engine. On the close stills, counting the pixels of the colour of the sample, the three pieces of F3 cover 449 square units of the frame and their powder 569.

F3 holds in L6 and L7. `fraction-weigh` and `balls-drop` play the three pieces 1.7 times as large as their first drawings, and Luca approved both on 2026-12-10, on `fraction-weigh-larger-pieces.mp4` and `balls-drop-larger-pieces.mp4` of `plans/animations/collection/proof`.

The engine holds the amount in two parts. A piece that states a `Fracture` breaks into cells of its own outline down to its `smallest` size. The powder is a mass of `Grains` with a stated `count`, drawn at the area of its grains over the packing. No step of the engine at `b8ec383` turns chips into grains, and how the chips hand over to the powder is open. `upstream/svgoat-smallest-pieces-never-join-grains.md` holds the finding with its reproduction.

What the engine does with the scene, read on a probe of 4 s at `b8ec383`, `/mnt/nvme/scratch/luca/collection-engine/pilot/src/bin/grind_probe.rs`, with its frames on `/mnt/nvme/scratch/luca/collection-engine/lab/out-l8/probe/first-sheet.png`. A shut tube with the inside of the vial, a lid as a body on its mouth, the three balls at density 8 and the three pieces with `Fracture::new(1.0e5, 4.0)` are shaken 5 units each way at 8 Hz from 0.5 s to 3 s, with a mass of 40 grains of radius 1 and 100 more added at 2 s. The balls break the pieces into 31 chips by themselves. The chips stay bodies to the end, no step names one, and a `fade` on the broken piece leaves them showing. The balls rise 44 to 72 units of the 132 the vial is long. While the tube shakes, the surface of the powder runs up the wall to its highest grain as a thin spike. A container takes an `inside` shape and an `anchor-mouth` that the drawings of the vial do not carry, and its opening stays open, so the cap has to be a body of its own.

| Probe of 4 s | Bodies and grains | Build | SVG at `b8ec383` | Pull request 71 at tolerance 0.05 | Pull request 71 at tolerance 0.5 | Pull request 72 at tolerance 0.05 | Gzipped, pull request 71 at 0.05 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| smallest piece of 4 units | 31 chips, 140 grains | 9.6 s | 3.16 MB | 1.95 MB | 1.74 MB | 2.09 MB | 0.23 MB |
| smallest piece of 1.5 units, no grains | 186 chips | 80 s | 16.16 MB | 9.56 MB | 8.31 MB | 9.93 MB | 1.17 MB |

The approved `balls-drop` is 45 KB and the heaviest cut scene, `flower-cut-scalpel`, 322 KB. Nearly all the bytes of both probes are the transform keys of thrown bodies, 2.68 MB of the 3.16 MB. Raising the tolerance of pull request 71 from 0.05 to 0.5 takes 0.21 MB more off the first probe and 1.25 MB off the second.

Measures of the stills, in the units of the frame. The mill stands in the middle of the frame. Its base is 152 wide from 172 down to 222, with its code plate 26 units square at (88, 184). The plate is 124 wide with its top at 144, the height of the pan of the balance, on a post that stays with the base. The hood is 148 wide between the middles of its walls, its top at 16, with corners of 40 units. The rack is as wide and as tall as the rack of the balance, 108 by 84, with posts that reach up to the bar. The bar is 108 wide and 8 thick, its top at 30.8 when it lies on the cap, which leaves 5.8 units under the hood when the plate is 5 units up. The vial is drawn at 0.62 of its drawing, its foot 12 units above the plate. The plate shakes 5 units each way. The close shot shows the vial at the size of its drawing, 1.613 times, its foot at (120, 206). The balls lie on the powder on the stills, and where they end in the scene is the engine's result.

The drawings. `style_sheet.py` draws the mill as `mill()`, `mill_plate()`, `mill_hood()`, `mill_rack()` and `mill_bar()`, and `export_assets.py` exports them as the parts `body`, `plate`, `hood`, `rack` and `bar` of the asset `mill`. The base is placed by its top left corner, the plate by the middle of its top, the hood by the middle of its mouth, the rack by the middle of its foot and the bar by the middle of its lower edge. The bar lies 105.24 units above the foot of the rack, one unit into the cap of the vial that hangs there.

Two scenes. Luca chose on 2026-12-10 that L8 is composed up to the start of the shake while the three findings of the two grinds are with `svgoat`. The engine cuts at the same place. A `contain` step moves the vial into the rack of the mill, and the engine refuses that step for an instance that states `Mechanics`, with the error `Transferred`, read on `/mnt/nvme/scratch/luca/collection-engine/pilot/src/bin/move_probe.rs`. The vial of the grind states `Mechanics`, since the balls and the pieces are bodies in it. So `vial-clamp` takes the vial from the balance into the shut mill, and the grind is a scene that opens on the pose `vial-clamp` ends on. Luca approved `vial-clamp` as a scene of its own on 2026-12-10, on `plans/animations/collection/proof/vial-clamp.mp4`.

### `vial-clamp`, the vial into the mill

The mill stands 200 units to the left of the balance, as far as the tube of L5 and the filter of L6 stand to its right, so neither instrument shows in the frame of the other. The vial is `inside` the rack of the balance, with its balls and its pieces `inside` it and its strap and its cap attached to it. One `release` step frees it with all it carries and one `contain` step puts it into the rack of the mill. Both steps fall while the vial is clear of both racks, since a free instance is drawn over the upper plate of a rack and a contained one behind it.

| Beat | Seconds | Motion |
| --- | --- | --- |
| rest | 0 to 0.4 | the shut vial in its rack on the pan, the camera close on it, the pose L7 ends on without its check |
| back | 0.4 to 1.3 | the camera draws back 1.613 times on `GLIDE`, onto the balance |
| lift | 0.8 to 1.4 | the vial rises 108 units on `GLIDE`, until its foot is clear of the posts of the rack of the mill and all but its foot is above the frame. The pan and the rack spring 3 units up by 0.88 s, are 2 units under where they rest by 1.1 s and rest by 1.35 s, and the vial, still inside the rack, moves with them. The display stays level |
| free | 1.4 | `release` frees the vial from the rack of the balance |
| travel | 1.4 to 2.3 | the vial goes 200 units left on `GLIDE`, and the camera goes to the mill on the same curve |
| in | 2.3 | `contain` puts the vial into the rack of the mill |
| down | 2.3 to 2.75 | the vial comes down 81 units on `SWAY`, between the posts, to 24 units above its seat |
| read | 2.85 to 4.3 | the scanner reads the code of the mill |
| seat | 4.35 to 4.55 | the vial drops 24 units on `GRAVITY`. The plate and the rack give 2 units by 4.63 s and are back by 4.95 s |
| bar | 5.0 to 5.3 | the bar comes down 56 units on `GRAVITY`, from above the frame onto the cap. The plate, the rack and the bar give 1 unit and are back by 5.7 s |
| hood | 5.75 to 6.5 | the hood comes from 180 units above its seat to 30 units above it by 6.15 s on `ARRIVE`, and down onto the base from 6.25 s on `GRAVITY`. The whole mill gives 2 units under it and is back by 6.9 s |
| close | 7.0 to 7.9 | the camera closes in 1.613 times on `GLIDE`, onto the vial |
| hold | to 8.3 | the pose the grind opens on. The seam fades out and in over 0.2 s |

Choices the storyboard does not make, which Luca approved with the clip.

1. The mill stands to the left of the balance.
2. The vial leaves by the top of the frame on its way, as the packet of L5 does. It passes over the posts of the rack of the mill, which reach up to the bar.
3. The pan springs when the vial leaves it and the display stays level, as in L7.
4. The vial stays upright all the way.
5. The plate gives under the vial and under the bar, and the whole mill gives under the hood, as the freeze dryer gives under its chamber.
6. The scene ends close on the vial with no check, since the check of L8 follows the grind.
7. The scene is named `vial-clamp`.

The scene. `vial_clamp` of `aps-animations/src/scenes/vial_clamp.rs` composes it, 8.3 s long, with no scene file. `plans/animations/collection/proof/vial-clamp-pose-of-rest.mp4` plays three loops of 8.7 s, with four of its frames on `pose-of-rest-frames.png` beside it. The style sheet shows the scene in the row "The grinding vial clamped in the mill, four key poses", held at 1.1 s, 3.6 s, 5.25 s and 8.1 s. Three tests of `aps-animations/tests/fixtures.rs` hold the scene. `vial_clamp_opens_as_balls_drop_ends` compares the state `balls-drop` ends in with the state this scene opens in, by `SceneState::diff` at 0.002 units. Of what `balls-drop` shows only the check may go, only what carries the strap and the cap may change, and what is new stands outside the frame. `vial_clamp_hangs_the_vial_in_the_mill_with_what_it_holds` reads the state the scene ends in, the vial `inside` `mill-rack` as high over its foot as in the rack of the balance, the cap, the strap, the balls and the pieces where they were on the vial, and the camera as close on the vial as the scene opens. `vial_clamp_shuts_the_mill_over_the_vial` reads the bar across the top of the cap and the hood on the base, around the rack and the bar.

Measures at `80c05b3`, on frames of headless Chromium at 720 pixels square, counting a pixel whose channel is more than 40 of 255 apart. The last pose of `balls-drop` and the first frame of this scene differ outside the check in 2634 pixels, in lines one pixel wide along the edges of the shapes and nowhere more than 160 of 255 apart. The camera of both composed files stands at the join on the same place and scale, (120, 181.81) and 1.6129. The build warns `OutOfBounds` 36 times and notes `NeverVisible` 23 times, for what stands or moves outside the view box of the scene, which the camera leaves for the mill. The scene writes 62 KB. In the wide view of the mill the wall of the vial is 8 units thick, since the engine keeps strokes at their width on the screen, and it hides part of the balls and of the pieces until the camera closes in.

### The grind in the mill, what the engine does with it

Read on 2026-12-10 at `9827d6e` with `/mnt/nvme/scratch/luca/collection-engine/pilot/src/bin/grind_scene_probe.rs`. The probe stands the mill, the plate, the rack, the bar and the vial as `vial-clamp` ends, the vial at 0.62 of its drawing with an `inside` shape and an `anchor-mouth` added to `grinding-vial/body`, and shakes the plate 5 units each way at 8 Hz from 0.5 s to 4.5 s of 7 s.

- A vial that states `Mechanics` stands free. The engine refuses it `inside` the rack, and refuses a cap that states `Mechanics` attached to it, both with the error `Mounted`. The vial and the cap stand at their places in the frame and take every tween of the plate, the rack and the bar.
- The grind plays at 0.62 with `Fracture::new(3.0e4, 4.0)`. With the mouth at 72 of the drawing no chip is left at 7 s and the powder holds 296 grains. With the mouth at 68, flush under the cap, one chip is left and the powder holds 277.
- A grain inside the scaled vial shows at the scale of the vial. Drawn at radius 1 it shows at 0.62 and the pieces grind into 296 of them. Drawn at 0.62 it shows at 0.38 and the pieces grind into 778, in a scene of 2.4 MB.
- The amount of the powder. At `9827d6e` the powder paints 1.92 times the green of the pieces, since the engine there counts the outline of 5 units in the colour of the paper that each piece carries. The three pieces fill 481 square units, 153 grains of radius 1, and cover 923 with their outlines. Luca's word is one amount of sample from the pieces to the powder, and on 2026-12-10 he chose that the engine should give grains for the green alone. `upstream/svgoat-ground-body-gives-grains-for-its-paper-outline.md` holds the finding. At `80c05b3`, which holds its answer, the same probe ends on 156 grains with the mouth at 72 and 157 with the mouth at 68, with no chip left, no `Settling`, 0.88 MB and 0.79 MB, and 748 and 669 elements against the limit of 600.
- The pace of the grind follows the toughness of the pieces, read at `80c05b3` with the mouth at 68. At `3.0e4` the first powder shows 0.3 s into the shake and the last chip is gone 0.9 s into it. At `1.0e5` the pieces are whole for 0.7 s, the chips show from 1.2 s to 2.5 s into the shake and one chip is left at 7 s, with 143 grains. At `3.0e5` nine chips are left with 16 grains, and at `1.0e6` four chips with no grain.
- The bodies start free of the vial. A ball or a piece that states `Mechanics` cannot be stated `inside` the vial, and the engine holds a body inside a container only once it moves clear of the walls. The three balls, which lie on the walls of the foot, are drawn over the wall of the vial with their paper outlines until 0.517 s, 0.017 s into the shake, and the pieces until 0.002 s. `upstream/svgoat-body-at-rest-in-a-container-stays-free-of-it.md` holds the finding with its reproduction, and the picture beside it shows the pose `vial-clamp` ends on next to the probe at 0 s, 0.3 s and 0.6 s.
- A body collides on its outline widened by half its stroke, so the balls, drawn with a paper outline of 2 units, and the pieces, drawn with one of 5 units, rest apart by their outlines. `balls-drop` and `vial-clamp` end on the pose the bodies rest in, read under "L7, the three steel balls", and bodies released on it move less than 0.4 units of the drawing in 3 s.
- A free vial is drawn over the upper plate of the rack, where the vial of `vial-clamp`, `inside` the rack, is drawn behind it. The probe states the rack before the vial.
- At `80c05b3` the scene of the probe reports `ElementLimit`, 669 elements with the mouth at 68 and 748 with the mouth at 72, against the limit of 600 that a scene states no other for, and writes 0.79 MB and 0.88 MB. The heaviest approved scene, `flower-cut-scalpel`, writes 322 KB.

### The grind scene, its beats and what is open

The scene opens on the pose `vial-clamp` ends on and carries L8 from the shake to the check. Luca asked for it to be composed on 2026-12-10. `vial_grind` of `aps-animations/src/scenes/vial_grind.rs` composes it, 3.82 s long, with no scene file. Luca read the clip on 2026-12-10 and refused the look of the powder, extremely spiky and reading as a liquid, under "The powder through the shake" below. `svgoat` at `5117edd` draws grains in flight apart from the powder they leave. On the clip composed there he asked the same day for the shake to "stop earlier and last less once the whole thing is grounded", so the shake ends 0.3 s after the last chip is gone. Luca approved the scene, its name, its pace and its weight on 2026-12-12 on the playlist clip `freezer-to-balance-to-the-deep-freezer.mp4`, which plays it.

| Beat | Seconds | Motion |
| --- | --- | --- |
| rest | 0 to 0.4 | the pose `vial-clamp` ends on, close on the vial in the shut mill |
| shake | 0.4 to 2.4 | the plate, the rack, the bar, the vial and the cap go 5 units up and 5 units down eight times a second, 16 times, each stroke on `SWAY`. The balls fly the length of the vial, the pieces break into chips and the chips grind into powder |
| settle | 2.4 to 3.0 | the plate is back where it stood, the powder lies in the foot and the balls on it |
| check | 3.0 to 3.32 | the check pops beside the vial, at (170, 160) of the close frame |
| hold | to 3.82 | the pose L9 opens on. The seam fades out and in over 0.2 s |

What each instance is in each beat.

| Instance | rest | shake | settle, check and hold |
| --- | --- | --- | --- |
| `hood`, `mill` | still | still | still |
| `plate`, `mill-rack`, `bar` | still | keyed, 5 units each way at 8 Hz | still, where they stood |
| `vial` | drawn by `grinding-vial/body`, stands in the frame, states `Mechanics`, stated before the rack | keyed with the plate, its walls throw what it holds | still, where it stood |
| `cap` | stands in the frame, states `Mechanics`, shuts the mouth | keyed with the plate | still |
| `strap-shut` | attached to the vial | rides the vial | rides the vial |
| `ball-0` to `ball-2` | bodies of density 11.8, released at 0 s | thrown | on the powder, inside the vial |
| `piece-0` to `piece-2` | bodies that state a `Fracture` and grind into `powder`, released at 0 s | break into chips, which grind into grains | gone |
| `powder` | a mass of no grain, `inside` the vial | takes the grains of the chips | 153 grains in the foot |
| `check` | at no size | at no size | pops at 3.0 s and stays |
| camera | close on the vial, 1.613 times | holds | holds |

The opening, read at `16cf353`. The engine holds the balls and the pieces inside the vial from the first frame and draws them behind its wall. Released on the pose of rest, no body moves more than 0.12 units of the frame or turns more than 1.9 degrees in the 0.4 s before the shake. The engine refuses a vial that states `Mechanics` `inside` the rack, with `Mounted`, so the vial stands in the frame and the rack is stated after it, which draws the whole rack over the vial, its strap and its cap. The posts and the lower plate of the rack reach none of the three. On frames of headless Chromium at 720 pixels square, the last frame of `vial-clamp` and the first of this scene differ in 1386 pixels by more than 40 of 255 in a channel, in lines one pixel wide.

The drawings. The part `body` of `grinding-vial` carries the room the engine holds bodies in, the inside of the wall from the lower edge of the shut cap down to the foot, `VIAL_ROOM` of `style_sheet.py`, and the anchor `mouth` under the cap. The engine clips what an instance holds to the room of its drawing. `powder-grain` is a disc of radius 1 with no outline, which the vial at 0.62 shows at 0.62.

Settled. `balls-drop` and `vial-clamp` end on the pose the bodies rest in, under "L7, the three steel balls".

Proposed, Luca's to approve on the clip, as the choices of `vial-clamp` were.

1. The name of the scene, `vial-grind`, and the seconds of the shake, 2 s.
2. The pace of the grind. The pieces take `2.4e4` for a unit of crack, `BRITTLE` of the scene, and the balls are bodies of density 11.8, `STEEL`. On instants 30 a second the three pieces stand whole until 0.10 s into the shake and are broken at 0.13 s, chips show until 1.5 s into it, and no chip is left.
3. The weight of the scene, 863 KB at `5117edd`, more than twice the heaviest approved scene. The scene states a limit of 800 elements, which the build stays under.

The pace against the toughness, read at `16cf353` on `/mnt/nvme/scratch/luca/collection-engine/pilot/src/bin/grind_scene_probe.rs` with the pose of rest, the strokes on `SWAY` and a scene of 12 s. The probe counts the tracks of pieces and chips that show every 0.1 s.

| Toughness | First piece breaks, s | Last chip gone, s | Chips left at 12 s | Grains |
| --- | --- | --- | --- | --- |
| `2.0e4` | 0.6 | 0.7 | 0 | 157 |
| `2.5e4` | 0.6 | 1.7 | 0 | 156 |
| `3.0e4` | 0.6 | 1.4 | 0 | 157 |
| `3.5e4` | 0.6 | 1.1 | 0 | 158 |
| `4.0e4` | 0.7 | 1.9 | 0 | 158 |
| `5.0e4` | 0.6 | 2.3 | 0 | 155 |
| `6.0e4` | 0.6 | never | 2 | 127 |

The pace against the toughness at `3cb3456`, with the daylight on the balls, read on the frames of the scene as composed, 30 a second.

| Toughness | Last chip gone, s | Chips left at 4 s | Grains |
| --- | --- | --- | --- |
| `3.2e4` | 1.8 | 0 | 158 |
| `3.7e4` | 2.2 | 0 | 158 |
| `4.0e4` | never | 1 | |
| `4.1e4` | 2.6 | 0 | 158 |
| `4.2e4` | 2.6 | 0 | 157 |
| `4.3e4` | 2.4 | 0 | 158 |
| `4.4e4` | 1.8 | 0 | 158 |

The shake ends at 2.4 s. The mouth of the vial stands inside the cap, whose drawing leaves a gap between its lid and its ring. At `4.3e4` a chip shows through that gap for one frame at 1.2 s, and at `4.4e4` one grain does.

The toughness at `88fcef1`, read from the state the scene ends in with `/mnt/nvme/scratch/luca/collection-engine/pilot/src/bin/grind_left.rs`. That build of `svgoat` takes every `f64` operation through `libm`, so that a scene composes to one motion on every target, which moves the last digits of the motion. The grind is chaotic and plays otherwise from the first blows. At `9c3e011`, which the lock holds, the scene ends in the same state.

| Toughness | Chips left as the scene ends | Grains |
| --- | --- | --- |
| `3.2e4` | 1 | 136 |
| `3.6e4` | 0 | 153 |
| `3.8e4` | 1 | 133 |
| `4.0e4` | 1 | 137 |
| `4.2e4` | 1 | 137 |
| `4.4e4` | 1 | 138 |

The scene states `3.6e4`. A toughness that leaves no chip on one build of the engine leaves one on another, so the table is read again whenever the lock moves, with the tables of `ground.rs` and `dosed.rs` and what `centrifuge-spin` and `extract-take` state of the scene before them. A grind of more strokes, which would leave no chip over a span of toughness, is Luca's to choose.

The tests. Two tests of `aps-animations/tests/fixtures.rs` hold the scene. `vial_grind_opens_as_vial_clamp_ends` compares the state `vial-clamp` ends in with the state this scene opens in, by `SceneState::diff` at 0.002 units, under the same camera. What `vial-clamp` shows stands alike, only the vial is drawn by another drawing, what is gone stood outside the frame, the powder opens with no grain and the check at no size. `vial_grind_ends_with_the_powder_in_the_foot_of_the_vial` reads the state the scene ends in, with no piece and no chip left, every grain under the code of the vial, each ball inside the vial under 5 units a second, what the shake moves where it stood, and the check beside the vial between the posts of the rack.

Measures at `5117edd`. The build raises 61 diagnostics. Three are `Settling`, one for each ball, and the others are `OutOfBounds` and `NeverVisible` for what stands outside the view box of the scene, which the camera leaves for the mill. It raises no `ElementLimit`. The scene holds 172 steps, 165 of them the strokes of the shake, writes 863 KB and ends with 157 grains. As it ends the balls move 0.4 to 0.8 units a second and turn 5 to 6 degrees a second.

The proof. `plans/animations/collection/proof/vial-grind-short-shake.mp4` plays three loops of 4.4 s. The style sheet shows the scene in the row "The dried sample ground in the mill, four key poses", held at 0.2 s, 0.9 s, 1.5 s and 3.7 s. `ground.rs` holds the state the scene ends in, the three balls and the 153 grains, which `ethanol-dose` opens on, and `ethanol-dose-after-short-grind.mp4` beside the proof plays that scene on it.

A finding. Bodies that lie on each other keep turning in place for seconds after they stop, and the build warns `Settling` for them. On the probe, after the shake, a ball stays within 0.01 units of its place for 7 s while it turns 1 to 6 degrees a second, and each of seven runs of 6 s at other settings warns `Settling` for one to three balls. The scene as composed at `5117edd` warns for all three. `upstream/svgoat-bodies-at-rest-keep-turning.md` holds the finding with its reproduction, three discs in a still tube with no grain, read at `16cf353` and at `main` at `f777732`. It is not requested.

A finding on the build. At `3cb3456` a debug build composes this scene and `ethanol-dose` to another motion than a release build, from the first frame, and each build repeats itself. The tests, the tables of `ground.rs` and `dosed.rs`, the toughness and the clips are read on release builds, and `build_sheet.py` draws the key poses of the style sheet with a release build of the `stills` task. `upstream/svgoat-scene-composes-differently-in-debug-and-release.md` holds the finding with its reproduction, three discs dropped into a still tube, which compose to four motions in the release and debug builds of the machine and of `wasm32-wasip1`. It is not requested.

A finding on the playlist clip. At `e5e4880` 7 frames of this scene on `freezer-to-balance-to-the-extract-thin-beads.mp4`, between 0.41 s and 1.14 s of the scene, show a blue hairline among the pieces, 1 to 3 pixels tall and up to 28 wide at 720 pixels. The vial states a `liquid` part at `scale_y` 0 and holds none. The engine keys the outline of that liquid under the floor of the vial, and over its ceiling while a stroke speeds the vial down faster than the `gravity` of the liquid, and it moves the outline straight between two keys, through the inside of the vial. The track `vial--surface-liquid` has 60 keys, 35 under the floor and 25 over the ceiling, and read at 1001 instants the outline lies between the two at 293. `upstream/svgoat-empty-liquid-drawn-while-its-pull-turns-over.md` holds the finding with its reproduction, a shut tube with no liquid shaken 8 times a second, and a sheet of the 7 frames beside it. Luca asked on 2026-12-12 for its fix to be requested in `svgoat`, under the branch `upstream/empty-liquid-draws-nothing`, and the scene is left as it is.

A second way the empty liquid is drawn, measured at `e5e4880`. In `ethanol-dose` the vial holds nothing at first, and it is slid sideways, which tilts the pull on its liquid to one side and then to the other. Between two keys of a different tilt the straight move of the corners lifts the outline off the foot. Read 16 times between each two keys that hold nothing, the outline lies inside the vial at 44 of 782 instants, at most 47.5 square units between 4.959 s and 4.993 s, where the vial speeds sideways by -1369 and then by 1475 units a second squared. Frames of the playlist rendered every 5 ms from 66.570 s to 66.600 s show no blue there, and of its frames at 30 a second the first with blue in this scene stands at 6.86 s. The session of `upstream/empty-liquid-draws-nothing` reports the like on a tube with no liquid turned upside down, drawn at 34 of 1921 instants, and its fix, pull request 128 of `svgoat`, treats the shake alone. Luca chose on 2026-12-12 to keep this case noted here, with no finding written and nothing requested.

Both cases read at `54653c7`, the lock, which holds pull requests 128, 129 and 130 of `svgoat`. The engine outlines a liquid that holds nothing on one point. The track `vial--surface-liquid` of this scene has 2 keys, both of no area, the reproduction draws liquid inside the tube at 0 of 1921 instants, shaken 2, 4 and 8 times a second, and none of the 115 frames of this scene on `freezer-to-balance-to-the-deep-freezer.mp4` shows blue. In `ethanol-dose` the 18 keys of the vial that hold nothing have no area, and read 16 times between each two of them the outline lies inside the vial at 0 of 289 instants. `BALLS` of `centrifuge_spin.rs` holds where `wet-grind` leaves its balls at this lock.

The powder through the shake, what Luca refused. The engine draws the grains of a mass that lie inside its container as one shape, each column filled from the bottom of the container up to the highest grain over it, when a grain is under 2 units in the scene. A grain that flies through the vial so raises a spike from the foot to itself, and a heap the stroke down leaves in the air is drawn standing on the foot. `plans/animations/collection/proof/vial-grind-spikes.png` pairs six instants of the composed scene with the same run on a diagnostic build of the engine that draws each grain alone, and `vial-grind-surface-against-grains.mp4` plays the two side by side. Where the powder shows a blade up a wall or a peak, grains fly there. From 4.4 s, the shake over, the surface is the one a heap has.

The scene cannot clear the spikes on an engine that draws the powder so. A grain of 2 units or more in the scene is drawn alone, and the pieces then grind into 13 discs that read as gravel, with `Settling` warned for two balls. `upstream/svgoat-powder-surface-follows-grains-in-flight.md` holds the finding with its reproduction, read at `16cf353` and at `main` at `f777732`, where one grain let go over a still heap of 150 lifts the surface 53.5 units. Pull request 102 of `svgoat`, merged as `5117edd`, answers it.

The aim, in Luca's words of 2026-12-10. "We want to get to the point where it is powder, yes, it is just that the current powder animation is poorly made." The grind keeps its fine grains and is to read as a powder through the shake and at its end. The build that draws each grain alone shows where the grains are and is no look to reach.

## L9, the ethanol, what the engine does with it

Probed on 2026-12-10 at `b8ec383`, ahead of its storyboard, with `/mnt/nvme/scratch/luca/collection-engine/pilot/src/bin/dose_probe.rs`. The standard `dispenser` stands on the standard `bottle`, draws its cylinder full with `draw` and lets it out with `expel` over the tube of the probe of L8, which holds 143 grains and the three balls. Its frames are `plans/animations/style/options/dose-probe-frames.png` and `dose-plain-tube-frames.png` beside it.

- The engine doses. `draw` fills the see-through cylinder from the bottle and raises the plunger, `expel` lets the dose out at the tip as a stream, and a tube that states no `Mechanics` takes it and ends 0.243 full.
- A tube that states `Mechanics`, which the tube needs to hold the balls and the powder, takes the dose on `main` at `64200d8`, which holds pull request 92 of `svgoat`. The probe run there on 2026-12-10 lets the stream fall into the tube, which ends 0.243 full over the 143 grains and the three balls, all inside it, with no `Spilled`. The build warns `Settling` and `HiddenSurface`. `upstream/svgoat-stream-misses-a-modelled-container.md` holds the finding, read at `b8ec383`, where the stream fell through such a tube and the step `pour` missed it the same way. The crate locks `16cf353`, under that `main`, so L9 takes a lock update, and it opens on the pose the grind ends on, which waits on the powder.
- A tube with no `Mechanics` is no way around it. The balls fall through its walls and the powder inside it is refused with `UnmodelledContainer`.
- The part `body` of `grinding-vial` carries a `liquid` part under a clip of the inside, the anchor `pivot-liquid` at its foot, and the anchor `mouth` inside that clip. A mouth on the edge of the clip is no opening and nothing falls in through it.
- The dose sets the size of the cylinder of the dispenser. The cylinder of the standard `dispenser` holds 504 square units, which stand 0.243 of the depth of the tube of the probe. The level of 0.45 of the probe of L10 takes 1,452 square units, close to three such cylinders.

### The storyboard of L9, a draft on stills

Luca set the level on 2026-12-10. The ethanol stands at 0.45 of the depth of the vial, the lowest level read at which the wet grind of the probes takes up all the powder. In the drawing of the vial that level stands at 144.6, over the powder at 172 and just over the balls that lie on it.

Luca chose row D on 2026-12-10, from the four storyboards of `plans/animations/style/options/ethanol-storyboards.png`, and P1 and Q1 on `ethanol-point-stills.png` beside it. Both sheets are drawn by `/mnt/nvme/scratch/luca/collection-engine/lab/ethanol.py`. The stills draw the dispenser in the form F2 of the sheets of forms and the ethanol in `accent`.

Every storyboard opens on the pose the grind ends on. The hood lifts off, the bar goes up its posts and the shut vial rises out of its seat, as his description has it, "then take it out, add ethanol". The vial travels to the bottle with its dispenser, which stands on the bench, and waits under the spout at the size it has in the mill. Its cap swings open, the piston rises and the dose shows in the see-through cylinder, the piston comes down, the dose falls from the spout and the level rises over the powder. The cap shuts and the check shows. L10 takes the vial back to the mill.

| Row | Storyboard |
| --- | --- |
| A | the vial waits in the air under the spout, as it waits over its seat in `vial-clamp`, and the whole dispenser stays in the frame |
| B | as A, and a rack of two plates on the bench holds the vial under the spout, as the form B2 holds a vial wherever it waits |
| C | as B, and the camera closes in on the vial while the dose falls, until the vial shows at the size of its drawing, which takes the cylinder out of the frame |
| D, chosen | as C, and the scanner reads a code on the bottle while the vial waits, before the dose is drawn. The pouring of the schema names the dispenser as its instrument, `measured_with`, and L3, L5 and L8 each read the code of their instrument |

| Point | Stills |
| --- | --- |
| P, how the dose comes | P1, chosen, one stroke of a cylinder that holds the dose. P2, three strokes of a cylinder a third as tall |
| Q, the paint of the ethanol | Q1, chosen, `accent`, as on the probes. Q2, `second`. Q3, ink, the paint of the drop of ethanol in the table of colours of `plans/animation-style.md`, under which the ink balls show by their outline alone |

What no row holds. A vial that stays in its seat in the mill cannot take the dose, since the spout of a bottle that stands on the bench cannot reach over the rack of the plate at the height of the mouth.

What the scene takes from the engine. The vial states `Mechanics` for the balls and the powder, so it stands free and takes the tweens of its way, as in the grind, and no `contain` step moves it. The scene needs `svgoat` at `69ec2ba` or later, which lands a stream in a vessel that states `Mechanics` wherever the view box of the scene lies, and it opens on the pose of the grind, which waits on the powder. It plays drawings of its own in the form F2, `ethanol-bottle` and `ethanol-dispenser`, as the stills of row D draw them.

The dose in the cylinder. The engine keeps the area of the liquid from the cylinder to the vial, so the dose that fills the vial to 0.45 stands 18.95 units tall in a cylinder 28.8 wide. The stills of row D draw it 2.4 times as tall.

### `ethanol-dose`, its beats and what is open

The scene opens on the pose `vial-grind` ends on and carries L9 from the open mill to the check. `ethanol_dose` of `aps-animations/src/scenes/ethanol_dose.rs` composes it, 11.25 s long, with no scene file. It reads where the grind leaves the balls and the 153 grains of the powder from the table of `aps-animations/src/scenes/ground.rs`, which the scratch binary `grind_exit` prints from the end of `vial-grind`, so the table is read again whenever the grind changes.

| Beat | Seconds | Motion |
| --- | --- | --- |
| rest | 0 to 0.4 | the pose `vial-grind` ends on without its check, close on the shut vial in the shut mill |
| back | 0.4 to 1.3 | the camera draws back 1.613 times on `GLIDE`, onto the mill |
| hood | 0.6 to 1.35 | the hood rises 30 units by 0.85 s on `SWAY`, hovers, and leaves by the top of the frame from 0.95 s on `GLIDE`, 180 units above its seat |
| bar | 1.4 to 1.7 | the bar goes 56 units up its posts on `GLIDE` |
| lift | 1.8 to 2.4 | the shut vial rises 105 units out of its seat on `GLIDE`, until all but its foot is above the frame |
| travel | 2.4 to 3.3 | the vial goes 185 units left on `GLIDE`, and the camera goes to the dispenser on the same curve |
| down | 3.3 to 3.95 | the vial comes down 183 units on `SWAY` into the rack on the bench, which waits 30 units to the right of the spout |
| open | 4.05 to 4.65 | the cap swings 150 degrees back on `SWAY`, clear of the spout, and the bent strap takes the place of the shut one from 4.35 s |
| under | 4.75 to 5.2 | the rack and the open vial slide 30 units left on `GLIDE`, under the spout |
| read | 5.3 to 6.75 | the scanner reads the code of the bottle |
| draw | 6.85 to 7.45 | the piston rises 18.95 units, the dose shows in the cylinder in `accent` and the ethanol in the bottle falls 7.95 units |
| close | 7.55 to 8.45 | the camera closes in 1.613 times on `GLIDE`, onto the vial, which takes the cylinder out of the frame |
| dose | 8.55 to 10.15 | the piston comes down and the dose falls from the spout as a stream. The level rises from 8.7 s and stands at 0.45 of the depth of the vial by 10.2 s |
| check | 10.45 to 10.77 | the check pops beside the foot of the vial, between the posts of the rack, where the check of `vial-grind` stands from its vial |
| hold | to 11.25 | the pose L10 opens on, the vial open under the spout. The seam fades out and in over 0.2 s |

Choices the storyboard does not make, which Luca approved on 2026-12-10 with the clip `plans/animations/collection/proof/ethanol-dose.mp4`, three loops of 11.9 s.

1. The bench stands 215 units to the left of the mill, so neither shows in the frame of the other.
2. The hood and the bar leave the way they came in `vial-clamp`, and the mill stays open, since L10 takes the vial back.
3. The vial leaves by the top of the frame on its way, as in `vial-clamp`, and stays upright and shut until it hangs in the rack.
4. The rack takes the vial 30 units to the right of the spout and slides it under, since a vial cannot come down through the spout.
5. The cap stays on the vial and swings back on its strap, as it swung shut in `balls-drop`.
6. The bottle is glass, its ethanol in `accent`, which falls as the dose is drawn.
7. The stream comes out from under the spout and falls behind the upper plate of the rack and the code of the vial.
8. The powder stays a heap under the ethanol and the balls lie on it, ringed in the colour of the paper where the ethanol covers them. Nothing is taken up before the wet grind of L10.
9. The scene is named `ethanol-dose`.

The order of the cap. On 2026-12-11 Luca asked, on the clip of the playlist, for the cap to be open before the ethanol is poured and for its swing to show. The cap swings over 0.6 s while the rack waits clear of the spout, since a cap that swings under the spout goes through it, and the scene ends open. `wet-grind` shuts the cap once the rack has slid the vial out.

Six tests of `aps-animations/tests/fixtures.rs` hold the scene. `ethanol_dose_keeps_the_dose_in_the_cylinder_until_it_is_poured`, `ethanol_dose_pours_from_under_the_spout` and `the_ethanol_shows_in_its_bottle` hold what their names state. `ethanol_dose_opens_as_vial_grind_ends` compares the state `vial-grind` ends in with the state this scene opens in, under the same camera, the balls and the grains within the rounding of the table. `ethanol_dose_opens_the_cap_before_the_ethanol_is_poured` holds that the cap swings back over half a second or more, before the rack slides, and that the rack slides before the piston comes down. `ethanol_dose_ends_with_the_ethanol_over_the_powder` holds that a stream leaves the spout, that nothing is reported `Spilled`, that the vial ends 0.45 full and open in the rack on the bench with the balls at rest to the eye, and that the check shows whole in the frame. The style sheet shows the scene in the row "Ethanol onto the ground sample, four key poses", held at 6.0 s, 7.3 s, 9.6 s and 11.0 s.

Measures at `5117edd`. The scene writes 271 KB in 23 steps. The build raises no `Settling`.

The glint of the balls. Luca asked on 2026-12-10, on the clip of this scene, for the reflection on the steel balls to be the shine of a light and no painted shape, which turns with its ball. `upstream/svgoat-shine-of-a-body-turns-with-it.md` holds the request for a light source in `svgoat`, with its reproduction. In his words of the same day, "we need the light fix when it is ready across all of these scenes". `balls-drop`, `vial-clamp`, `vial-grind`, this scene, the wet grind and `centrifuge-spin` each state one light, `daylight` of `aps-animations/src/scenes/mod.rs`, a distant light towards (−3, −4), the upper left. The glint of `steel-ball` is the group `shine` of its drawing, which the engine keeps towards the light however the ball rolls. `steel_balls_shine_towards_the_daylight` of `aps-animations/tests/fixtures.rs` holds the glint of each ball within 15 degrees of the daylight where each of the six scenes opens and where it ends.

## L10, the wet grind, what the engine does with it

Luca asked on 2026-12-10 for the wet grind to be set up ahead of its storyboard, to find what it lacks. Two probes read it against `2d1a296`, the head of pull request 75 of `svgoat`, three commits over `main` at `9827d6e`, which gives a liquid `takes_up` and an `extract`. The liquid of both states a `Carried` of share 0 in the paint of the sample with a sedimentation of `1.0e-4`, an `Uptake` of the powder and an `Extract` in `#E17100`, a colour of the probes. Both shake 5 units each way at 8 Hz from 0.5 s to 4.5 s of 7 s.

The tube alone, `/mnt/nvme/scratch/luca/collection-engine/pilot/src/bin/wet_grind_probe.rs`. The tube of the probe of L8 at the size of its drawing holds a powder of 300 grains of radius 1, the three balls lying on it and a `liquid` part. Its frames are `plans/animations/style/options/wet-2d1-takes-0.12-frames.png`.

- The engine plays the wet grind. The liquid takes the heap up from its top, the liquid is veiled in the paint of the sample over the tint of its extract, and the balls sink through it to the foot of the tube. The exit state holds no grain, the solid the liquid carries and its extract, which the centrifuge of L11 packs.
- `Uptake.seconds` is the time a layer of grains takes to go in. At 0.12 the veil first shows 0.1 s into the shake, deepens by 0.04 at most from one key to the next, is nine tenths of its end 2.5 s into the shake, and no grain is left at 7 s. At 0.25, 101 of the 300 grains are left at 7 s. At 0.06 the veil is nine tenths of its end 1.3 s into the shake.
- A liquid under the top of its powder takes up the grains it covers. At 0.3 of the depth, with the powder reaching 0.39, 71 grains are left at 7 s. One dose of the standard `dispenser` stands at 0.243.
- A hard shake stirs with no ball in the tube. The reproduction of the finding, at half a second a layer, takes 61 of its 300 grains up in 3 s of shake with no disc in its tube.
- The balls rise and fall over 27 to 50 units while the tube shakes with the liquid at 0.45 to 0.75 of the depth, against 44 to 72 in the dry grind.
- Balls that lie on the powder never come to rest, and every run ends with one to three `Settling` warnings. In a tube never shaken, balls set 2 to 5 units over where they rest leave the powder whole for 5.5 s, and then the liquid takes 53 grains up by 7 s. The reproduction of the finding, at the gravity of `Mechanics::default()`, keeps all 300.
- The pellet packs 0.01 to 0.04 of the tube by 7 s. With a sedimentation of 0 no pellet forms.
- The scene of 7 s builds in 12 s to 18 s and writes 0.72 MB to 0.89 MB.
- The engine holds a standard `shake` and a `shaking` indicator, neither read yet.

| Liquid, share of the depth | Grains left at 7 s | Solid, share of the liquid | Veil, opacity |
| --- | --- | --- | --- |
| 0.30 | 71 | 0.97 | 0.98 |
| 0.45 | 0 | 0.61 | 0.78 |
| 0.60 | 0 | 0.37 | 0.61 |
| 0.75 | 0 | 0.27 | 0.52 |

The vial in the mill, `/mnt/nvme/scratch/luca/collection-engine/pilot/src/bin/wet_scene_probe.rs`. The probe stands the mill as `vial-clamp` ends, the vial at 0.62 of its drawing, with the powder, the balls and a liquid at 0.6 of the depth. The drawing `grinding-vial/body` takes a `liquid` part under a clip of its inside, the anchors `mouth` and `pivot-liquid`, and the cap the tag `closure`. Its frames are `plans/animations/style/options/wet-scene-in-mill-frames.png`.

- The wet grind plays in the mill at 0.62. The vial and the cap stand free and take the tweens of the plate, as in the dry grind.
- With 300 grains drawn at radius 1 and `Uptake.seconds` at 0.09, the veil first shows 0.1 s into the shake, is nine tenths of its end 2.2 s into it, and no grain is left at 7 s. At 0.12 one grain is left. With 780 grains drawn at 0.62, which show at 0.38 and paint the same area, 0.06 leaves none and 0.12 leaves 202.
- The liquid is thrown the whole length of the vial. Its surface swings up to upright and back over about six frames, and reaches 11 units of the drawing over the mouth, where the clip cuts it under the cap. In the tube at the size of its drawing the same shake leaves the surface 10 units under the mouth. A liquid at 0.5 of the depth reaches 9 units over the mouth.
- With the powder and the balls in it, a liquid at 0.6 of the depth stands at the upper plate of the rack when the vial rests, and the code on the vial covers the balls while they fly.
- One or two balls still move when the scene ends.
- The scene writes 0.85 MB.

Two findings of these probes are answered in `svgoat`. `upstream/svgoat-veil-level-under-waves.md` is answered on `main` at `1717242`, which holds pull request 82. `upstream/svgoat-liquid-takes-up-its-powder-in-one-frame.md` is answered on pull request 75, whose head `7206459` stands on that `main`. The probe of the vial in the mill, run at `7206459` with a sedimentation of 0, draws the top of the veil on the surface at each of the 1755 places read over its keys. With the sedimentation of `1.0e-4` its frames, `plans/animations/style/options/wet-scene-in-mill-veil-frames.png`, show a thin layer in the tint of the extract over the veil once the vial rests. L10 waits for pull request 75 and for the stream of L9.

Open for the storyboards of L9 and L10, and settled by Luca's approval of the playlist clip on 2026-12-12 as `ethanol-dose` and `wet-grind` play them. How far the ethanol stands over the powder, which sets how green the liquid ends and how much of the vial stays empty over it. The paint of the ethanol, `accent` on the probes, and the paint of the extract. Whether the vial of L10 states a sedimentation, or the liquid stays veiled to its top until the centrifuge of L11. How long the powder takes to go in. Whether the shake of the wet grind is as hard as the shake of the dry grind.

### The storyboard of L10, a draft on stills

Luca asked for it on 2026-12-10 and chose the same day, row A with P2, Q1, R1, S1 and a shake of 2 s. Four storyboards stand on `plans/animations/style/options/wet-storyboards.png` and the points they leave open on `wet-point-stills.png` beside it. `/mnt/nvme/scratch/luca/collection-engine/lab/wet.py` writes both. The stills of the storyboards are drawn by hand in the forms of L8 and L9. The stills of the points are frames of the probe of the vial in the mill at `5117edd`, with 157 grains drawn at radius 1 under ethanol at 0.45 of the depth.

Every storyboard ends close on the vial in the shut mill, as the dry grind does. The plate shakes, the ethanol takes the powder up and turns cloudy green, the balls sink to the foot, the plate comes back and the check shows beside the vial. The seconds stand for a shake of 2 s, the shake of the dry grind.

| Row | Storyboard | Seconds, about |
| --- | --- | --- |
| A, chosen | the way back whole, the way of L9 the other way round. The camera draws back onto the dispenser, the rack slides out from under the spout, the shut vial rises out of the frame, travels to the mill, which L9 left open, and comes down into its seat. The bar comes down, then the hood, and the camera closes in | 10 |
| B | as A, and the scanner reads the code of the mill while the vial waits over its seat, as in `vial-clamp` | 11.5 |
| C | the join between the scenes carries the vial. The scene opens on the open mill as the vial comes down, then the bar, the hood and the camera | 7 |
| D | the join carries the vial into the shut mill. The scene is the grind alone, close on the vial from its first frame | 4 |

| Point | Stills |
| --- | --- |
| P, the paint of what the ethanol takes out of the sample | P1, `#E17100`, an amber no role of the theme holds. P2, chosen, `bloom`. P3, `bark`. P4, none, the powder alone clouds the ethanol. A second row shows the four once the powder has settled, on a sedimentation of 0.02 over 9 s, which stands for the look a centrifuge leaves. Over `accent`, P1 clears to a khaki brown, P2 to an olive green, P3 to a grey brown, and P4 stays the blue of the ethanol |
| Q, whether the powder starts to settle before the scene ends | Q1, chosen, a sedimentation of 0, the ethanol stays cloudy to its top. Q2, `1.0e-4`, a thin clear layer shows at the top once the vial rests |
| R, how fast the ethanol takes the powder, `Uptake.seconds` | R1, chosen, 0.045, nine tenths in 0.9 s into the shake. R2, 0.09, 1.8 s. R3, 0.18, 3.5 s, with 2 grains left after a shake of 4 s. The scene states 0.04, which Luca accepted on 2026-12-11. With the bounces the vial with round code squares gives, 0.045 leaves 4 grains asleep under a ball in the foot and 0.04 leaves none |
| S, how far the plate shakes | S1, chosen, 5 units each way, as the dry grind, which throws the ethanol up one wall to the cap. S2, 2.5 units, which takes all the powder up as well, nine tenths in 1.7 s into the shake |
| T, how long the mill shakes | T1, 2 s as the dry grind, which leaves 8 grains of 157 at R2. T2, chosen, 2 s at R1, which leaves none. T3, 4 s at R2, which leaves none |

Read on the runs of the sheet. With a sedimentation of 0 and a shake of 4 s the veil ends at an opacity of 0.56. The runs warn `Settling` for up to four balls, which `upstream/svgoat-bodies-at-rest-keep-turning.md` describes.

### `wet-grind`, its beats and what is open

The scene opens on the pose `ethanol-dose` ends on and carries L10 from the bench back into the mill and to the check, row A of the storyboard. `wet_grind` of `aps-animations/src/scenes/wet_grind.rs` composes it, 11.02 s long, with no scene file. It reads where the dose leaves the balls and the 153 grains of the powder from the table of `aps-animations/src/scenes/dosed.rs`, which the scratch binary `dose_table` prints from the end of `ethanol-dose`, so the table is read again whenever the dose changes.

| Beat | Seconds | Motion |
| --- | --- | --- |
| rest | 0 to 0.4 | the pose `ethanol-dose` ends on without its check, close on the open vial in the rack under the spout |
| back | 0.4 to 1.3 | the camera draws back on `GLIDE`, onto the dispenser |
| aside | 1.4 to 1.85 | the rack and the open vial slide 30 units right on `GLIDE`, out from under the spout |
| shut | 1.95 to 2.55 | the cap swings 150 degrees shut on `SWAY`, and the shut strap takes the place of the bent one from 2.25 s |
| lift | 2.65 to 3.3 | the shut vial rises 183 units out of the rack on `GLIDE` |
| travel | 3.3 to 4.2 | the vial goes 185 units right on `GLIDE`, and the camera goes to the mill on the same curve |
| down | 4.2 to 4.8 | the vial comes down 105 units on `SWAY` into its seat in the open mill, and the plate gives under it |
| bar | 5.0 to 5.3 | the bar comes down onto the cap |
| hood | 5.5 to 6.25 | the hood comes back, hovers from 5.9 s to 6.0 s and sits on the base |
| close | 6.5 to 7.4 | the camera closes in 1.613 times on `GLIDE`, onto the vial |
| shake | 7.6 to 9.6 | the plate goes 5 units up and down 16 times, 8 times a second, with the rack, the bar, the vial and its cap. The ethanol stays in the foot of the vial, takes the powder up and turns a cloudy green within the first strokes |
| check | 10.2 to 10.52 | the check pops beside the vial, between the posts of the rack |
| hold | to 11.02 | the ethanol carries all the powder and the balls lie in the foot. The seam fades in over 0.2 s |

What stirs the ethanol, and what keeps it in the foot. A stroke of the shake speeds the vial up by about 12600 units a second squared. Under the `gravity` of 4000 that `svgoat` gives a liquid, the pull on the ethanol turns over at every stroke and the ethanol goes to the cap, the spikes Luca saw on the clip of the playlist on 2026-12-11. The ethanol of this scene states a `gravity` of 30000. Its `Uptake` states 0.04 s a layer, a `shaking` of 0.27 and a `stirring` of 400. The slide of the rack peaks at 0.06 of that pull, the lift at 0.18, the travel at 0.10 and the seating at 0.05, and a stroke of the shake at 0.42, so the way to the mill stays under the `shaking` and the shake passes it. The balls roll on the powder while the vial is carried. With a `stirring` of 50 they cloud the ethanol on the way. At `88fcef1` a ball passes 300 units a second against the vial as the lift ends, and with a `stirring` of 300 a veil of 0.04 shows from 3.4 s. With 400 nothing shows before the shake. The ethanol carries the powder in `sample` with a sedimentation of 0 and is tinted in `bloom`. The scene ends with no grain, the ethanol carrying what `centrifuge-spin` opens on, which a test holds.

What shuts the vial. The cap is a body the balls meet, and `svgoat` lets no body ride another, so the cap cannot be the closure of the vessel. The shut strap is. The state `shut` of the part `strap` of `grinding-vial` states `data-closure="cap"`, and this scene hangs it from the `mouth` of the vessel. A vial with no closure loses ethanol in the shake while the powder still lies in it as a heap. The level ends at 0.32 of the depth and the build warns `Spilled`. `ethanol-dose` hangs its straps from the foot of the vial, where the tag does nothing.

Five tests of `aps-animations/tests/fixtures.rs` hold the scene. `wet_grind_opens_as_ethanol_dose_ends` compares the state `ethanol-dose` ends in with the state this scene opens in, and holds that the ethanol opens carrying nothing. `wet_grind_shuts_the_cap_clear_of_the_spout` holds that the cap starts to swing once the rack has slid, swings over half a second or more and is shut before the vial rises. `wet_grind_keeps_the_ethanol_in_the_foot_of_the_vial` holds that the ethanol never reaches more than 15 units of the vial over where it rests. `wet_grind_takes_the_powder_up_in_the_shake` holds that the veil of the powder shows nothing up to 7.6 s and shows as the scene ends. `wet_grind_ends_with_the_powder_in_the_ethanol` holds that no grain is left, that nothing is reported `Spilled`, that the vial ends as full as it opened in the rack of the shut mill with the balls at rest to the eye, and that the check shows between the posts of the rack. The style sheet shows the scene in the row "The ground sample ground wet in the ethanol, four key poses", held at 2.3 s, 5.2 s, 8.3 s and 10.8 s.

Measures at `2438e20`, which holds pull request 110 of `svgoat`, the answer to `upstream/svgoat-liquid-takes-powder-up-while-carried.md`. The scene writes 774 KB in 216 steps. The build raises no `Settling` and no `Spilled`. `vial-grind` and `ethanol-dose` compose there to the bytes they compose to at `5117edd`.

Luca approved the scene on 2026-12-10 with the clip `plans/animations/collection/proof/wet-grind-shake-takes-the-powder.mp4`, three loops of 10.9 s, under the name `wet-grind`, with its pace, its weight and the shut strap as what shuts the vial.

## L11, the centrifuge, what the engine does with it

Probed on 2026-12-10 at `2438e20`, ahead of its storyboard, with `/mnt/nvme/scratch/luca/collection-engine/pilot/src/bin/spin_probe.rs`. The probe hangs the vessel of the wet grind and a blank on a plain rotor drawn in section, each turned with its mouth towards the axis, the vessel holding what `wet-grind` leaves in it, and spins the rotor 120 turns from 1 s to 5 s of 8 s.

What `wet-grind` leaves in the vial, read from its exit state with the scratch binary `wet_exit`. Ethanol at 0.45 of the depth, a `Carried` share of 0.3390 in `role:sample` with a sedimentation of 0, an `Extract` share of 0.3390 in `role:bloom`, a `Sediment` afloat of 0.2905 with no pellet, no grain, and the three balls inside the vial at (−0.01, −16.85), (6.76, −37.81) and (−7.07, −38.82) from its foot. The balls raise the surface of that ethanol to 0.5246 of the depth, and the powder is afloat in all of it.

- A `spin` step whose `axis` is `upright` whirls the rotor drawn in section. Nothing the rotor draws moves. The liquid of each vial it carries swings onto its outer wall while the rotor turns and lies level again once it stops.
- With a sedimentation of `1e-5` the solid packs towards the outer wall into a pellet of 0.0992 of the full vial, a third of the liquid, with none left afloat, and the liquid over it clears to the tint of its extract. The engine paints the veiled ethanol `#399C60`, the clear extract `#89A157` and the pellet `#009966`. Gravity alone packs a pellet of 0.002 in 6 s.
- The pellet stays against the outer wall of the foot once the rotor rests, towards 0.79 rad in the units of the vial at a lean of 45 degrees and 0.62 rad at 35.
- The stock `spin` dims the rotor and all it carries to 0.45 while it turns. A motion of the crate can state `AnimationContext::whirl` by itself and dim nothing.
- Three seconds after the spin the liquid is at rest. One second after it the build warns `Sloshing`.
- The engine refuses a vial that states `Mechanics` on the rotor, with the error `Mounted`, and a ball that states `Mechanics` inside a vial, with the same error. A whirl reaches only the liquid of what the rotor carries. The balls of the centrifuge are therefore drawings held in the vial, and no body moves in the spun vial.
- A free vial that states `Mechanics`, turned 35 or 45 degrees, keeps the three balls within 2.8 units of where `wet-grind` leaves them, read after 6 s of rest. The balls held where L10 leaves them lie where bodies would.
- A pose that turns an instance turns it about the middle of its drawing, so the foot of a turned vial leaves the anchor it hangs from.
- `Carried` is compared whole at a join, its sedimentation with it. `wet-grind` ends on a sedimentation of 0 and the centrifuge needs one above 0, so the join into L11 is a cut onto another drawing of the vial whichever storyboard is chosen.

### The storyboard of L11, a draft on stills

Four storyboards stand on `plans/animations/style/options/centrifuge-storyboards.png` and the points they leave open on `centrifuge-point-stills.png` beside it. `/mnt/nvme/scratch/luca/collection-engine/lab/centrifuge.py` writes both. The stills of the storyboards are drawn by hand in the forms D2 and D3 with the vial at 0.62 of its drawing, which asks for a rotor 332 units across and a camera drawn back to 0.6. The stills of the points are frames of the probe.

Every storyboard ends close on the vial of the sample in the rotor cut open, the clear extract over the pellet, and the check.

| Row | Storyboard | Seconds, about |
| --- | --- | --- |
| A | from above, the lid away. The scanner reads the code of the centrifuge while the shut vial waits over its place, the vial sits, and a blank goes into the place facing it. A second scene cuts the centrifuge open from the front. The lid is shut, the rotor spins, the liquids swing onto the outer walls and the powder packs, the rotor rests and the camera closes in | 6 and 9 |
| B | as A with no code read | 4.5 and 9 |
| C | one scene, cut open from the front throughout. The code on the front of the centrifuge is read while the vial waits over its bore, both vials go down into their bores, the lid comes down, then as the second scene of A | 12 |
| D | the load of A from above, then the lid shuts and the rotor spins under it, seen from above. A second scene cuts the centrifuge open only to show the pellet | 9 and 4 |

What the rows cost. From above the two vials show as two violet caps, and only the order they go in tells the sample from the blank. Cut open, two bores show and the six other places of the rotor do not. In D the engine plays no spin on a liquid, and the pellet is stated as the pose the second scene opens on.

| Point | Stills |
| --- | --- |
| E, what the engine plays | four frames of the probe at 45 degrees, at rest, spinning up, at speed and at rest again. It holds no choice |
| P, how the spin shows cut open, where nothing the rotor draws moves | P1, the rotor and the vials dim to 0.45, the stock `spin`. P2, two arcs about the axis and nothing dims. P3, both |
| Q, how far the bores lean | Q1, 35 degrees. Q2, 45 degrees, on which the storyboards are drawn |
| S, what the blank holds | S1, ethanol to the level of the sample. S2, ethanol to 0.62 of the depth, for the weight of the balls |

Open beside the sheets, and settled by Luca's approval of the playlist clip on 2026-12-12 as `centrifuge-spin` plays them. Whether the centrifuge shows its time or its speed, as the freeze dryer of L3 shows its cold and its time, or nothing, as the mill of L8. The display of L3 draws digits, `h`, `°` and `−`, so a reading in seconds or in turns a minute asks for new signs. Whether the load from above ends on a check of its own in rows A, B and D.

Luca asked on 2026-12-10, before choosing a row, to see how the rows move and whether the vial turns horizontal. Four clips play them on draft drawings, `centrifuge-preview-C-cut-open-fixed-angle.mp4`, `centrifuge-preview-cut-open-swing-out.mp4`, `centrifuge-preview-A-above-then-cut-open.mp4` and `centrifuge-preview-D-spin-from-above.mp4` in `plans/animations/style/options/`. `/mnt/nvme/scratch/luca/collection-engine/lab/centrifuge_assets.py` writes the drafts and `/mnt/nvme/scratch/luca/collection-engine/pilot/src/bin/centrifuge_story.rs` plays them at `2438e20`, with a sedimentation of `3e-6` and no scanner. Row B moves as row A.

A rotor of either kind plays. In a rotor of fixed bores, the kind of the form D3, the vial keeps its lean and the liquid alone turns. In a rotor of swinging buckets the vial hangs upright at rest and swings to the horizontal at speed, and its pellet packs at the tip of its foot. A bucket that states its `pivot` at its hinge turns about it, the vial rides the bucket, and the whirl of the rotor reaches the liquid through the bucket. With the buckets horizontal 0.5 s into the spin the pellet packs towards 1.50 rad in the units of the vial, the foot lying at 1.57.

Luca chose on 2026-12-11 row A and the fixed-angle rotor. L11 is two scenes. The first shows the centrifuge from above with its lid away, where the scanner reads its code, the vial of the sample sits and a blank goes into the place facing it. The second cuts the centrifuge open from the front, with the rotor of the form D3, whose bores lean and hold the vials still while the liquids turn.

The points the sheets left open, as Luca settled them the same day.

| Point | Choice |
| --- | --- |
| P, how the spin shows cut open | P2, two arcs about the axis, and nothing dims |
| Q, how far the bores lean | Q2, 45 degrees |
| S, what the blank holds | S2, ethanol to 0.62 of the depth, the weight of the sample with its balls |
| What the centrifuge reads while it spins | nothing, as the mill of L8 |
| The load from above | ends on a check of its own once both vials sit |

### The first compose of L11

Composed on 2026-12-11 at `2438e20` as two scenes, `centrifuge-load` from above and `centrifuge-spin` cut open with the rotor drawn still and two arcs for its spin. The three sections below hold what Luca found on its clips and the probes that followed. "`centrifuge-spin`, composed" states the scene that stands.

### The turn of the rotor seen cut open, a probe

Luca found on 2026-12-11, on the clip of `centrifuge-spin`, that the cut open view does not show the rotor turning. Seen from the front a rotor keeps its outline while it turns, and the scene holds the vials still, so only the arcs and the liquids tell of the spin. He chose to have the two vials trade sides. Probed the same day at `2438e20` with `/mnt/nvme/scratch/luca/collection-engine/pilot/src/bin/trade_probe.rs`, which stages `centrifuge-spin` again and adds a motion that states a `ScaleX` track on the root of the rotor, the cosine of the angle turned.

- The engine takes the track through 0 down to −1 and back. What the rotor carries follows it. The vials, their straps, caps and balls thin towards the axis, cross it and open out mirrored on the other side, so the sample and the blank trade sides, and each stands steeper the nearer the axis it is.
- The `whirl` on the part `rotor` of the same instance plays beside the track. The ethanol of each vial lies on its outer wall on either side of the axis. The build raises nothing, and the vial ends with a pellet of 0.0992, none afloat, towards 0.81 rad.
- The whole drawing of the rotor thins with its instance and is gone where the track crosses 0. The probe therefore draws the rotor as two things. A body with the hub and the stem stays, and the two bores with the seats `right` and `left` are the instance that whirls, trades and carries the vials. Where the track crosses 0 the bores and the vials are gone for a frame and the body stands whole.
- The turn seen follows the speed of the `whirl`, gathered over the first fifth of the spin and lost over the last. The 120 turns of the `whirl` cannot be drawn one by one, so the track states fewer.

Two clips on these draft drawings, `centrifuge-preview-vials-trade-sides-8-turns.mp4` and `centrifuge-preview-vials-trade-sides-5-turns.mp4` in `plans/animations/style/options/`, play 8 and 5 turns seen over the 4 s of the spin, 2.5 and 1.6 turns a second at speed.

Luca asked on the two clips, the same day, that a vial not show while it moves behind the axis. The probe gained two motions for it.

- `Hide` states the opacity of a vial and of its bore from the sine of the angle turned. A vial shows while it passes in front of the axis and fades over a tenth of its reach as it turns behind, the blank half a turn off the sample. The strap, the cap and the balls a vial carries fade with it. Both vials show at rest, each at its side.
- `Orbit` carries a vial round the axis at its full width. It changes the offset of the vial by the cosine of the angle turned and its lean by the arc tangent of that cosine, so the vial stands upright where it faces the eye, and it takes back what a turn about the middle of the drawing moves the foot by. The bore, a drawing of its own that states its `pivot` at its seat, goes with it. The rotor no longer thins, and the `whirl` on it still throws the ethanol of the vial that shows.
- An instance attached to the bowl draws under what the rotor carries, so the lid stands free in the frame for it to cover the bores that pass under it.
- With `Orbit` the pellet ends towards 1.67 rad, at the tip of the foot, where the still vial packs it towards 0.81 rad, against the outer wall.

Two clips, `centrifuge-preview-vials-go-round-hidden-behind-5-turns.mp4` with `Orbit` and `centrifuge-preview-vials-trade-sides-hidden-behind-5-turns.mp4` with the thinned vials, both with `Hide`, play 5 turns seen.

Luca answered the thinned clip the same day. The spin needs a model in three dimensions that is projected. The thinned vials are out. They are the exact projection of the flat drawing of the section turned about the axis, which is why they read as a card that flips.

### The spin as a model in space that is projected, open

`svgoat` holds nothing in three dimensions at `2438e20` or at `b1ad435`, and its tracker holds no issue or pull request on it, searched on 2026-12-11. Its `whirl` and its `spin` about the `upright` axis turn nothing that is drawn. `Orbit` of the probe is the place and the lean of a projected vial worked out by hand, seen level from the front. It leaves out the length a vial loses where it leans towards the eye, a factor of 0.71 at 45 degrees, and any order by depth.

Three kinds of model answer the words, and Luca chooses.

| Kind | What is modelled | What it gives and what it leaves |
| --- | --- | --- |
| A skeleton in `aps-animations` | the axis of the rotor, its seats and the axis of each vial as points in space, turned about the axis of the rotor and projected. A motion of the crate turns the projection into the place, the lean, the length and the opacity of the drawings | each vial goes round as a body, shortens where it leans towards the eye and hides by its depth. It runs on the engine as locked. A vial stays one flat drawing, so its mouth and its cap never show from another side |
| A place in space in `svgoat` | the engine gives an instance a depth, and a turn about an axis that lies in the drawing moves, shortens and orders what it carries | the same picture, held by the engine for every scene. It is a request upstream, and the scene waits for it |
| Solids | the rotor and the vials as solids of revolution from their outlines, projected to paths at every key, the liquid worked out inside | every side of a vial shows. Neither the engine nor the crate holds any of it, and these parts leave the drawings of the style sheet |

Open beside the kind, where the eye stands. Level with the rotor, as the section is drawn, a model shows what `Orbit` shows with the vials shortened. Raised by some degrees the rim of the rotor shows as an ellipse and the vials go round on one, which no flat motion gives, and the section and the hidden back pass have to be settled again for it.

Luca set the model aside the same day. A model in space asks for physics in space in the place of the physics in the plane the engine holds, which risks growing far more complex. He put another storyboard forward to explore in its stead.

### The section, then the centrifuge from above, then the section, a storyboard of Luca's

| Step | What shows, in Luca's words |
| --- | --- |
| 1 | the section, and the vial and the counter balance are inserted |
| 2 | once the code is scanned, a rotation of the view, which now shows the top of the centrifuge |
| 3 | the centrifuge rotates |
| 4 | back to the section, the contents now separated |
| 5 | the vial is taken out of the centrifuge for the next step |

Probed on 2026-12-11 at `2438e20` with `/mnt/nvme/scratch/luca/collection-engine/pilot/src/bin/centrifuge_views.rs`, which plays the five steps as one scene of 15.2 s on the drawings of the first compose and three drafts cut from `centrifuge-top`, a body, a rotor that turns and a see-through cover.

- The engine plays it whole and raises nothing. The section and the centrifuge from above stand in the one scene at the one place, the axis of the view from above on the point the camera holds of the section, both at 0.6.
- `flip` of the crate tips the view. The rotor of the section hangs from the bowl, so the bowl with all it carries thins to a line and the view from above opens from that line, and back. A step of 0.34 s leaves no empty frame between the two.
- The rotor of the section whirls while it is unseen, under the view from above. The vial comes back with a pellet of 0.0992, none afloat, towards 0.79 rad, as the still spin leaves it, so the separated contents are what the engine packed and no pose is stated for them.
- Seen from above the stock `spin` about the axis `out` turns the rotor with the two caps on it and dims them while they turn.
- The vial goes into its bore and comes out of it by a `tween` that turns it with the lean of the bore, and the scanner reads the code plate on the front of the section.

The beats of the preview, `centrifuge-preview-E-section-then-above-then-section.mp4` in `plans/animations/style/options/`.

| Seconds | Beat |
| --- | --- |
| 0.5 to 2.3 | the vial of the sample goes into the bore right of the axis, then the blank into the bore left of it |
| 2.6 to 4.0 | the scanner reads the code of the centrifuge |
| 4.2 to 4.8 | the lid comes down |
| 5.0 to 5.34 | the view tips to the centrifuge from above, under its see-through cover |
| 5.7 to 9.3 | the rotor makes 7 turns |
| 9.6 to 9.94 | the view tips back to the section |
| 10.4 to 11.2 | the camera closes in on the vial, clear over its pellet, and widens again from 12.2 |
| 12.3 to 12.9 | the lid goes up |
| 13.1 to 14.0 | the vial comes out of its bore and stands upright over it |
| 14.3 to 14.62 | the check pops |

Luca chose on 2026-12-11.

| Point | Choice |
| --- | --- |
| The five steps | they stand |
| The lid | as in the preview. It shuts in the section before the view tips, shows from above as a see-through ring with its handle, and lifts in the section before the vial comes out |
| When the code is read | first, while the vial waits over its bore, before the vials go in |
| The scenes of L11 | one scene of about 15 s, `centrifuge-spin` |
| Where the vial ends | upright over its bore, in the frame, the check beside it. L12 opens with a cut |

Stated to Luca with the questions. The camera closes in on the pellet as in the preview, and nothing dims while the rotor turns from above.

### `centrifuge-spin`, composed

Composed on 2026-12-11 at `2438e20`, in `aps-animations/src/scenes/centrifuge_spin.rs`, 15 s. The centrifuge is drawn at the size of the vial at 0.62 of its drawing, and the camera shows it at 0.6. The clip is `plans/animations/collection/proof/centrifuge-spin.mp4`.

| Drawing | What it holds |
| --- | --- |
| `centrifuge/body` | the body cut open, the walls and the floor of the bowl, the code plate and the grille. The point `lid` is the middle of the rim, and `pivot` the middle of the body, the line it thins to as the view tips |
| `centrifuge/carrier` | the rotor cut open, the part `rotor`, with two bores at 45 degrees. The points `right` and `left` are the seats of the feet of the vials |
| `centrifuge/lid` | the lid cut open |
| `centrifuge-top` | the body from above, its bowl open |
| `centrifuge-top/carrier` | the rotor from above, the part `rotor`, a disc with the mouths of eight bores and the hub. The points `sample` and `blank` lie inside the part, where the caps of the two vials show, so the caps ride the part as it turns |
| `centrifuge-top/cover` | the lid from above, a ring inside the bowl and its handle, seen through |
| `grinding-vial-top` | the shut grinding vial from above, its cap and its strap |

| Seconds | Beat |
| --- | --- |
| 0 to 0.4 | the frame `wet-grind` ends on, without its check. The camera is close on the shut vial in the shut mill, which stands 340 units left of the axis of the centrifuge |
| 0.4 to 2.4 | the camera draws back to the mill, the hood lifts off, the bar goes up its posts and the vial rises 105 units out of its seat, on the spans of `ethanol-dose` |
| 2.4 to 3.4 | the vial goes 445 units right and 13 down on `GLIDE`, to upright over the bore right of the axis. The camera follows it, as far from it as it stood over the mill, which keeps the raised hood and bar out of the frame |
| 3.4 to 4.0 | the camera draws back to the whole section, at 0.6 |
| 4.0 to 5.45 | the section. The scanner reads the code plate while the vial of the sample waits upright over the bore right of the axis |
| 5.45 to 5.8 | the vial turns 45 degrees to the lean of its bore, its foot over the mouth, 86 units up the axis of the bore from the seat |
| 5.8 to 6.2 | the vial slides down the bore along its axis |
| 6.1 to 6.5 | the blank comes down from above the frame and turns to the lean of the bore left of the axis, its foot over the mouth. It starts while the vial still slides, which leads the eye to it |
| 6.5 to 6.85 | the blank slides down its bore |
| 6.85 to 7.35 | the two facing vials are held, as Luca asked on the clip on 2026-12-11. A test holds that the vials, the centrifuge and the camera keep their poses and that the lid stays above the frame |
| 7.15 to 7.75 | the lid comes down 230 units onto the rim, from above the frame, where it shows from about 7.45 s. A test holds its underside 14 units or more above the lip of both vials at every instant |
| 7.75 to 8.09 | the view tips to the centrifuge from above |
| 8.09 to 10.09 | the rotor makes 4 turns under the lid, the caps of the two vials going round |
| 10.09 to 10.43 | the view tips back to the section |
| 10.43 to 11.13 | the camera closes in on the vial of the sample, to 1.45, the ethanol clear over the pellet |
| 11.23 to 11.83 | the lid rises |
| 11.38 to 11.78 | the vial slides up out of its bore along its axis, under the rising lid |
| 11.78 to 12.28 | the vial stands upright again where it waited |
| 11.38 to 12.28 | the camera draws back to 0.6 while the vial moves, as Luca asked on the clip on 2026-12-11. It moves fastest first, on the curve `ARRIVE`, so the vial stays whole in the frame, which a test holds for the foot and the lip of the vial at every instant from when the camera first shows the whole section. Another test holds that the camera draws back at no instant at which the vial is still once the rotor has spun |
| 12.03 to 12.35 | the check pops, left of the centrifuge and above it, while the vial still rights itself |

The scene opens on the frame `wet-grind` ends on, which the test `centrifuge_spin_opens_on_the_frame_wet_grind_ends_on` holds for the mill, the vial, its cap and its balls. Luca asked for that continuity on 2026-12-11, on the second clip of the playlist. The mill stands 340 units left of the axis of the centrifuge, so neither shows in the frame of the other. The balls are drawings the vial holds, each where `wet-grind` leaves it and turned as it leaves it. A drawing takes no room in a liquid and the balls of `wet-grind` are bodies, which do, so the vial is filled to 0.5246 of its depth, where the ethanol of `wet-grind` stands over its balls. A test holds the two surfaces 0.05 units of the vial apart or less. The carry tilts the ethanol by up to 15 units of the vial between its walls.

The scene lasts 12.85 s. Its spans follow `plans/stale-intervals.md`, which Luca asked for on 2026-12-11 on the clips of the scene. A step that tells something starts once the one before it has ended and its grace has passed, and the motion that only serves a step plays over it. The spans rest 0.4 s on the opening pose, 0.37 s on the dwell of the scanner, which is that of `read-code`, 0.4 s on the two facing vials and 0.5 s on the check. The test `no_scene_rests_longer_than_half_a_second` holds on the poses of the tracks that nothing stands still for longer than half a second before the seam fades, and `centrifuge_spin_takes_the_vial_out_while_the_lid_rises` that the vial does not wait for the lid. The rotor at full speed shows pictures already seen for 0.86 s, over the 0.5 s put forward for a recurrence.

- The section and the centrifuge from above stand at the one place, the axis of the view from above 47 units over the foot of the axis of the section, on the middle of the body. `flip` of the crate tips the view in 0.34 s. The rotor, the vials and the lid of the section ride the bowl and thin with it, and the rotor, the caps and the lid from above ride the body from above.
- The rotor from above turns by `twirl`, a motion of the crate, which states the turn of the part `rotor` at the pace of `whirl` and dims nothing. A test holds that the two views never show together, and that the rotor turns one way, only under the view from above, and rests on whole turns.
- While the view from above shows, `whirl` turns the rotor of the section 120 turns, unseen, which packs the powder. No pose is stated for the pellet.
- The vial opens holding what `wet-grind` leaves, ethanol up to 0.5246, a `Carried` share of 0.3390 and an `Extract` share of 0.3390, the powder afloat in all of it, which a test holds against the exit state of `wet-grind` and against the surfaces of the two scenes. A `Sediment` counts areas of the liquid as drawn, the room of the balls included, so the vial opens with 0.3838 afloat and ends with a pellet of 0.1301. Its sedimentation is `3e-6`. The blank holds ethanol at 0.62 and nothing else.
- The ethanol of the vial and of the blank states the `gravity` of `wet-grind`, 30000 units a second squared, the pull of the earth at the scale of the drawing of the vial. The vial travels 445 units from the mill to the centrifuge in 1 s, and `centrifuge_spin_keeps_the_ethanol_in_the_foot_of_the_vial_on_its_way` holds that over the rise and the way the ethanol stays within a unit of the foot of the vial and reaches less than 15 units over where it rests. The pellet ends towards 0.8346 rad, which `extract-take` opens on.
- A vial goes into its bore and comes out of it by two `tween`s. One turns it to the lean of the bore while its foot stays clear of the mouth, which lies 77 units up the axis from the seat, and the other slides it along the axis. `seat` takes back what the turn about the middle of the drawing moves the foot by. The balls are drawings inside the vial at the places the probe read from `wet-grind`.
- Luca found on the clip of 2026-12-11 that a vial taken straight into its bore cut through the wall of the rotor, and asked for a way to detect such a breach of the solids. He chose a build diagnostic of `svgoat`. `upstream/svgoat-keyed-bodies-cross-without-a-warning.md` holds the request, launched the same day on the branch `upstream/crossing-solids-raise-a-warning`. Until the lock holds it, the test `centrifuge_spin_slides_the_vials_along_their_bores` holds that a vial whose foot lies under the mouth of its bore is turned with the bore and on its axis, and another holds that the lid waits above the blank.
- The build raises neither `Spilled` nor `Sloshing`. A test holds it with the pellet against the outer wall of the foot, none afloat, the level kept, the vial back upright where it waited and in the frame, the blank in its bore, fuller and clean, the lid above the frame, the view from above unseen and the check in the frame, clear of both vials.

Open.

- The diagnostic of `svgoat` for solids that cross merged on 2026-12-11 as its pull request 118. The lock does not hold it yet, and what the vial, the rotor and the bowl state to be tested is not written.
- The diagnostic of `svgoat` for rests and recurrences, requested on 2026-12-11 on the branch `upstream/rests-and-recurrences-raise-a-warning`.
- How long the rotor spins. Luca's approval of the clip of 11.55 s.

## L12, the extract off the pellet

### The storyboard of L12, a draft on stills

Four storyboards stand on `plans/animations/style/options/extract-storyboards.png` and the points they leave open on `extract-point-stills.png` beside it. `/mnt/nvme/scratch/luca/collection-engine/lab/extract.py` writes both. The stills are drawn by hand, the grinding vial G1 and the extract vial H2 at 0.62 of their drawings, the micropipette E1 at 0.8 of its drawing, and the clear extract and the pellet in the paints of the sheets of L11.

Every storyboard opens with a cut from `centrifuge-spin` onto the bench. The shut grinding vial hangs in the right seat of a rack of two plates, its pellet on the wall of its foot that lay outwards in the rotor, under the clear extract and with its three balls. The open extract vial hangs in the left seat, its code on its side just under the upper plate of the rack. The cap of the grinding vial swings open and the micropipette comes down from the top of the frame. Its tip stops above the balls, the plunger rises and the level falls to the pellet. The pipette lifts and travels to the extract vial, the plunger comes down and the level rises there. The cap of the extract vial snaps shut and the check pops.

| Row | Storyboard |
| --- | --- |
| A | both vials and the whole pipette held in the frame. The scanner reads the code of the extract vial before the pipette comes |
| B | as A, and the camera closes in 1.613 times on the vial the tip is in, the grinding vial and then the extract vial |
| C | as B, and the code of the extract vial is read last, once the extract is in and the cap is shut |
| D | as B with no code read. The balance of L13 reads the code of the extract vial |

What the rows cost. Held in the frame, the vials show at 0.62 of their drawings and the level falls in the foot of the grinding vial, behind the balls. Closed in, one vial shows at a time and the pipette shows as its tip and the end of its shaft. In A and B the code is read on an empty vial, as L6 reads the code of the grinding vial before the pieces fall. In C the brackets of the scanner stand over the upper plate of the rack.

| Point | Stills |
| --- | --- |
| P, what becomes of the grinding vial and its pellet | P1, it stays open in its seat to the check. P2, its cap shuts too and it stays. P3, it leaves by the top before the check |
| S, how the extract goes over | S1, one stroke takes all of it. S2, two strokes |

Open beside the sheets, and settled by Luca's choices below and his approval of the playlist clip on 2026-12-12 as `extract-take` plays them. The paints of the clear extract and of the pellet, which the stills take from the sheets of L11. How much the tip leaves over the pellet, since the three balls lie in the foot and the tip stops above them. Whether the micropipette drops its tip once the extract is given.

Luca chose row A on 2026-12-11. Both vials and the whole pipette stay in the frame, and the scanner reads the code of the empty extract vial before the pipette comes.

On point P he answered the same day. "I believe it would be thrown out? I am not sure what are the standard practices at labs, but I do not believe such things are reused and as such the vial is most likely binned". The grinding vial with its pellet is waste once the extract is taken. He then chose P3 by `ask`, with the sources on the steel balls below before him. The vial leaves by the top of the frame before the check, its pellet and its three balls inside, and the scene draws no bin and no wash. On point S he chose S1 the same day. One stroke of the micropipette carries the extract over.

On the depth of the tip he chose T2 of `plans/animations/style/options/extract-tip-stills.png` the same day. `svgoat` lets a tool draw liquid only while its tip lies under the surface, so the level of the grinding vial falls no lower than the end of the tip. The end of the tip stops over the notch between the two upper balls, level with their tops, and about two thirds of the clear extract goes over. The stills of T2 fill the vial to 0.45 of its depth, the ethanol without the room the balls take, and show the level ending in the notch. `centrifuge-spin` leaves the level at 0.5246, as high as the balls raise it in `wet-grind`. On 2026-12-12 he chose by `ask`, on `plans/animations/style/options/extract-level-stills.png`, that the stroke stays as large. Two thirds of the ethanol go over, the level ends at 0.435 and the balls stay covered. The scene is named `extract-take`, his choice by `ask`.

What written sources say of the steel balls, read on 2026-12-11. The protocol of the Stanford ChEMH for metabolite extraction from plant tissue grinds in Eppendorf tubes with one 5 mm steel ball on a Retsch MM 400. It keeps the ball in the tube through the centrifuge, and after the extract is drawn it takes the balls out and cleans them "before returning them to the container of steel balls labeled clean" (step 14 of <https://github.com/Stanford-ChEMH-MCAC/protocols/blob/master/sample_preparation/general_metabolite_extraction_from_plant_tissue.md>, whose cleaning protocol is an unwritten `TODO`). The manual of the Retsch MM 400 cleans grinding balls "with alcohol, petroleum ether or normal household washing-up liquid" and allows a household dishwasher (section 10.1.5 of <https://www.wolflabs.co.uk/documents/Retsch_Mixer-Mills_MM400-manual.pdf>). The guide "Cleaning Your Beads" gives steel beads a wash in laboratory detergent of a few minutes, a rinse as short, three changes of absolute ethanol, isopropanol or acetone to take the water off, then air or a warm oven, and counts about ten uses before a bead wears down (<https://d2gdaxkudte5p.cloudfront.net/system/product_documents/Cleaning%20Your%20Beads_1.pdf>). A care note for steel grinding parts asks that they be dried quickly after cleaning (<https://labfriendcoredataprod.blob.core.windows.net/labfriendcore-data-prod/files/Cleaning_grinding_parts_EN_D_web.pdf>). A search excerpt of the handbook of the QIAGEN TissueLyser LT reads "Do not reuse the stainless steel beads" at the end of a protein protocol, and the handbook itself did not open to confirm it. No source read here is the protocol of the laboratory this procedure belongs to.

### `extract-take`, composed

Composed on 2026-12-11 in `aps-animations/src/scenes/extract_take.rs`, 11.52 s.

| Drawing | What it holds |
| --- | --- |
| `pair-rack` | a rack of two seats on the bench, its front plate drawn over the vials. The origin is the middle of its foot |
| `extract-vial` | the small vial the extract goes into, a container with the part `liquid` and its code. The origin is its foot and the point `mouth` its opening |
| `extract-vial/cap` | the cap of the extract vial, drawn shut, which turns about its hinge |
| `extract-vial/strap` | the strap of the shut cap |
| `pipette` | the micropipette, a tool whose origin and point `tip` are the end of its tip. The part `liquid` is the lower 44 units of the cone, and the part `button` goes down 9 units |

The scene opens on the frame `centrifuge-spin` ends on, which two tests hold it to. The centrifuge stands cut open, the shut grinding vial upright over its bore with its level at 0.5246, its pellet and its three balls. Luca asked for that continuity on 2026-12-11, on the clip of the playlist. The centrifuge stands 340 units left of the rack, so the rack, the extract vial and the pipette open outside that frame. The extract vial hangs empty and open in the left seat of the rack. Drawn at 0.8 of its drawing the pipette is 168 units tall in a frame of 240, and the rims of the vials stand at 136. It waits with the end of its tip 90 units above the frame, over what the camera shows while it is drawn back. The code of the extract vial stands 21 of its units under its rim, as far as the code of the grinding vial stands under its own, which shows it whole under the front plate of the rack.

| Seconds | What happens |
| --- | --- |
| 0 to 0.4 | the frame `centrifuge-spin` ends on, without its check |
| 0.4 to 1.4 | the grinding vial goes 271 units right on `GLIDE`, to over its seat in the rack, and the camera goes to the rack on the same curve, as far back |
| 1.4 to 2.0 | the vial comes down 166 units on `SWAY` into the right seat, and the camera closes in on the rack on the same curve |
| 2.2 to 3.65 | the scanner reads the code of the extract vial |
| 3.7 to 4.3 | the cap of the grinding vial swings back |
| 4.1 to 5.0 | the pipette comes down from above the frame, its button pressed on the way, its tip to over the notch between the two upper balls |
| 5.1 to 6.0 | the button rises and the tip draws 0.85 of what it holds. The level of the grinding vial falls from 0.5246 to 0.435, over the balls, which reach up to 0.332, and the end of the tip lies at 0.335 |
| 6.1 to 8.05 | the pipette rises, crosses over the open cap of the extract vial and comes down into it |
| 8.15 to 8.95 | the button goes down and the extract vial fills to 0.37 of its depth |
| 9.05 to 9.75 | the pipette leaves by the top of the frame, and the cap of the extract vial swings shut from 9.55 to 10.15 |
| 10.1 to 10.7 | the grinding vial leaves by the top of the frame with its pellet and its balls |
| 10.7 to 11.02 | the check pops |

The whole pipette is in the frame while it draws and while it gives, which a test holds it to. While it crosses only its tip is in the frame, since the tip has to clear the open cap of the extract vial, whose top stands at 86.

The pipette is drawn under the vials and the rack, which a test holds it to. The code, the rim and the wall of a vial show over the tip that is down in it, and so does the front plate of the rack. The liquid of a vial hides what of the tip it wets. The extract in the tip shows once the tip is lifted clear of the rim.

`svgoat` swings the liquid of a carried tip as it does the liquid of an open vessel, where a real tip holds its liquid by the air above it and its surface does not lean. The crossing takes 1 s, which leans the surface in the tip by a few degrees on the frames of the clip. A crossing of 0.55 s leans it by about 25.

Approved by Luca on 2026-12-12 on the playlist clip `freezer-to-balance-to-the-deep-freezer.mp4`. The grinding vial leaves with its cap open. The pipette keeps its tip and leaves by the top. The paints follow the scene of L11.

## The beads after L12, a scene of lab practice

Luca asked for the beads cleanup on 2026-12-12 and chose by `ask` that it is a scene of its own after `extract-take`. No step of the schema cleans the beads, so the scene fills no slot of the procedure. Labs take the beads out of the grinding vial and wash them for reuse, as the sources under "What written sources say of the steel balls" have it.

### The storyboard of the beads, a draft on stills

Three storyboards stand on `plans/animations/style/options/beads-clean-storyboards.png`, drawn by `/mnt/nvme/scratch/luca/collection-engine/lab/beads_clean.py`. Every storyboard opens with the grinding vial of `extract-take` coming back down from the top, where that scene leaves it, its extract taken, its pellet in its foot and its cap swung back. It tips, the three beads drop out, and it leaves by the top again with its pellet, so `extract-take` keeps P3 as approved. The vial is drawn at 0.62 of its drawing, as in L12, and the beads at 0.62 of theirs.

| Row | Storyboard |
| --- | --- |
| A | the beads drop into a sieve resting on a beaker, the wash bottle of `blade-clean` rinses them, they glint clean, and the sieve tips them into the jar of clean beads, which glints too |
| B | the beads drop into a beaker of ethanol, the beaker swirls, the ethanol is poured off, they glint clean and go into the jar of clean beads |
| C | the beads drop into a jar of beads to be washed later, marked by a drop, and its lid shuts. No wash is drawn |

What the rows cost. A draws three new things, the beaker, the sieve and the jar, and B draws the beaker and the jar. B paints the ethanol in `accent` as L9 does. C draws the jar alone and is the shortest. F11 leaves the jar no word, so a glint marks the beads clean and a drop marks them for washing.

Luca chose on 2026-12-12 by `ask` that the scene plays at the end of `freezer-to-balance`, after `vial-box-freeze`, once the extract is stored. On the row he answered "Is that the standard procedure? If so, ok". The guide "Cleaning Your Beads" of RPI, read again that day, washes steel beads in laboratory detergent for a few minutes, rinses them in water as briefly, takes the water off with three changes of absolute ethanol, isopropanol or acetone, and dries them in air or a warm oven. No source read describes a sieve under a wash bottle, so row A is not the standard procedure. Row B is the nearest, a soak in a beaker poured off, with one change of ethanol for the whole wash and no drying.

Luca then chose by `ask` that the scene shows the wash of the guide. Its storyboard, row D, stands on `plans/animations/style/options/beads-wash-storyboard.png` and the points it leaves open on `beads-wash-point-stills.png`, both drawn by the same script. The vial comes back down, tips and leaves by the top, and the beads drop into the empty beaker. A bottle tipped in from the left pours detergent over them for a short wash. The detergent leaves, a bottle pours water, the water leaves, and a bottle pours ethanol three times, each change leaving before the next. The beads go into an open steel tray, where warm air rises over them, and then into the jar of clean beads, which glints. The check confirms.

| Point | Stills |
| --- | --- |
| P, how a liquid leaves the beaker | P1, the beaker tips to the left on its foot and the liquid runs off its lip out of the frame, the beads held back in its foot. P2, the level sinks away and no pour is drawn |
| T, how the three liquids tell apart | T1, detergent in `bloom` with bubbles on its surface. T2, water clear with two paper waves. T3, ethanol in `accent`, as in L9 |

Luca chose on 2026-12-12 by `ask` row D as drawn, P1 and T1 to T3. Each liquid leaves by the beaker tipping to the left on its foot, its liquid running off the lip out of the frame and the beads held back in its foot. Detergent is painted in `bloom` with bubbles on its surface, water clear with two paper waves, ethanol in `accent`.

`svgoat` warns `Spilled` when liquid poured off a lip falls out of the frame, which P1 as drawn would raise five times. Luca chose by `ask` the same day that a waste beaker stands on the bench at the left and takes every pour in view, through the `pour` motion of `svgoat`.

### `beads-wash`, composed

`beads_wash` of `aps-animations/src/scenes/beads_wash.rs` composes the scene in 34 s, with no scene file. It opens with the grinding vial above the frame holding what `extract-take` leaves in it, which `beads_wash_opens_holding_what_extract_take_leaves` of `aps-animations/tests/fixtures.rs` holds, and `beads_wash_ends_with_the_beads_in_the_jar` holds its end. The vial tips in two moves, first to 80 degrees while its mouth comes over the wash beaker and then to 140 degrees about its mouth, since a vial that travels while it pours flings the stream past the rim of the beaker. Each bottle hangs over the waste beaker and pours 0.9 of its liquid into the wash beaker, which swirls under the marks of the wash and pours 0.7 of what it holds off into the waste beaker, the beads held in its foot. `svgoat` at `54653c7` paints a poured liquid with the paint of the vessel it lands in, so every wash shows in `bloom` until `svgoat` takes https://github.com/LucaCappelletti94/svgoat/pull/131. `freezer-to-balance` of `aps-animations/src/playlists.rs` ends on the scene, entered on the frame it opens on after the check of `vial-box-freeze` fades.

### Residues and the protocol of the wash

Luca asked on 2026-12-12 whether the wash leaves residues and carries one sample over to the next. The guide of RPI is written for cell disruption and checks only that the dried beads pour freely. The procedure ends on LC-MS, and the guide of Waters on contamination in LC-MS says "Never wash glassware with detergents or in a dishwasher". Which protocol the scene shows waits on how the lab cleans its steel beads, which Luca asks the lab.

## The sonicator, an instrument for later scenes

Luca's words of 2026-12-12, "We will likely need sonication nevertheless in other contexts, so we likely want to prepare that instrument and animation". The forms of the instrument stand on `plans/animations/style/options/sonicator-forms.png` and how a sonication shows on `sonication-point-stills.png`, both drawn by `/mnt/nvme/scratch/luca/collection-engine/lab/sonicator.py` from the forms of the lab. The stills of I1 and of row S lay the three beads loose on the floor of the basin, those of I2 and I3 in the wash beaker with ethanol in `accent`, and no instrument carries a code yet.

| Row | Point | 1 | 2 | 3 | 4 | Luca's choice |
| --- | --- | --- | --- | --- | --- | --- |
| I | the sonicator | direct, the beads lying loose in one row on the floor of the basin in the cleaning liquid that fills it | indirect, a beaker of ethanol held from the rim in the water of the basin | probe dipped into the beaker | none | I1 as a plain basin, I1 or I2 waits on the lab |
| S | how the sonication shows, on I1 | the surface shimmers and droplets fly | bubbles rise in the liquid | drawn arcs of ultrasound rise from the floor of the basin | the display counts the minutes beside a clock | S1 with S2, as the still S5 draws them |

What the rows cost. I1 and I2 draw an open steel basin with its rim turned out, set on the unit under it that holds the generator and the controls, the form Luca named on 2026-12-12 as "just a basin with the tool below it". The beads lie in one row wherever they are, as round steel does. I1 fits a watery detergent, which goes straight into the basin, and lays the beads on its floor, which the manuals of the baths advise against and Luca chose for a plain basin. I2 fits ethanol, which is flammable and never goes into the basin, so it stays in a beaker held by a holder laid across the rim. I3 needs no bath and touches what it sonicates, so the probe is cleaned between samples. The points of row S combine. S1 needs the surface of the liquid as a drawing of fine fast ripples with droplets over it, S2 needs bubbles that rise and burst, S3 arcs that grow and fade, which are a drawn sign of the sound and nothing a bath shows, and S4 a display that counts as the freeze dryer counts.

### `beads-sonicate`, composed

Luca chose on 2026-12-12 by `ask` that the plain basin is animated before the lab answers. `beads_sonicate` of `aps-animations/src/scenes/beads_sonicate.rs` composes it in 4.4 s, with no scene file and in no playlist. The drawings `sonicator`, `shimmer-rising`, `shimmer-falling`, `droplet` and `rising-bubble` come from `export_assets.py`. The beads lie on the floor of the basin in detergent painted `bloom`, as in `beads-wash`. The bath runs from 0.3 s to 3.3 s. Its surface shimmers through the motion `shimmer` of `aps-animations/src/motions.rs`, two ripples whose crests stand where the other has its troughs swapping every 0.12 s. Droplets are thrown up from the surface, the beads tremble on the floor through the motion `tremble`, 0.8 units to each side every 0.07 s with a lift of half that on every third swing, and bubbles rise from the beads, steps that go with the shimmer and tell nothing of their own, and a `hold` from 1.3 s to 3.1 s marks the run as a deliberate dwell. The check pops at 3.8 s. `beads_sonicate_raises_bubbles_in_the_detergent` of `aps-animations/tests/fixtures.rs` holds every bubble under the surface and between the walls of the basin, and each bead within a fifth of its width of where it lies, never under it, and back there once the bath stops.

## L13, the extract on the balance

### The storyboard of L13, a draft on stills

Three storyboards stand on `plans/animations/style/options/extract-weigh-storyboards.png` and the point they leave open on `extract-weigh-code-stills.png` beside it. `/mnt/nvme/scratch/luca/collection-engine/lab/weigh_extract.py` writes both. The stills are drawn by hand, the extract vial H2 at 0.62 of its drawing with its code where `extract-take` has it, the balance B2 as L5 draws it and the rack of L6 on its pan.

Every storyboard weighs the shut vial once, as S5 asks. The vial has a pointed foot, so it hangs in the rack of L6, which waits on the pan, with its foot 32 units over the pan. The vial lands, the pan gives, the line of the display swings and lies level, and the check pops. The display is the one of L5.

| Row | Storyboard |
| --- | --- |
| A | close all along. The scene opens on the pose `extract-take` ends on, the vial rises out of its seat and the camera follows it to the balance, 200 units to the right of the bench. The code of the balance is read while the vial waits above the rack |
| B | a cut to the balance, held in the close shot of L5. The code of the balance is read, then the vial comes down from the top of the frame |
| C | a held wide shot, the rack of L12 beside the balance, both at 0.6 of their size |

What the rows cost. The rack on the pan reaches up to 60 of the frame and the vial is 73 units tall, so a vial that waits above the rack does not fit over the close shot of L5. In A the camera stands 20 units higher while the code of the balance is read, which puts the feet of the balance under the frame, and it comes down with the vial. In B the vial shows only as it enters the rack, and the scene opens with a cut, as L12 does. In C the vial shows at 0.37 of its drawing and its code 7 units square.

| Point | Stills |
| --- | --- |
| K, which code the step reads at the balance | K1, the balance, before the vial lands. K2, the vial, once it hangs on the pan. K3, the balance, then the vial. K4, none |

What stands behind K. The weighing step of the schema names the balance in its slot `weighed_with`, which the reading of L5 fills for the packet. `extract-take` reads the code of the vial before the pipette comes. In K2 and K3 the brackets of the scanner stand over the upper plate of the rack and over the strap of the cap.

Luca chose row A on 2026-12-11, and K1 the same day, both by `ask`. The scene stays close and the camera follows the vial from the bench to the balance, and the scanner reads the code of the balance while the vial waits above the rack. The rack waits on the pan when the camera arrives, as row A draws it. The scene is named `extract-weigh`, after `packet-weigh` and `fraction-weigh`.

The join from L12, which was open beside the sheets, Luca approved on 2026-12-12 on the playlist clip `freezer-to-balance-to-the-deep-freezer.mp4`.

### `extract-weigh`, composed

Composed on 2026-12-11 in `aps-animations/src/scenes/extract_weigh.rs`, 5.62 s. The clip is `plans/animations/collection/proof/extract-weigh.mp4`, with five of its frames on `extract-weigh-key-poses.png` beside it.

The scene draws nothing new. It holds the balance of L5 with its display, the rack `pan-rack` of L6 on the loaded pan, the rack `pair-rack` of L12 on the bench, and the extract vial with its cap and its strap, which `extract_take::capped` states for both scenes. The drawing `pair-rack` carries the anchor `focus` at the middle of the frame L12 shows it in, which the camera opens on. The scanner on the code of the balance is `balance::SCANNER`, which `packet-weigh` reads with too.

The view box is the close shot of the balance, as in L5. The frame of the bench stands 220 units to its left, which keeps each rack out of the frame of the other. The vial is drawn under both racks, so the upper plate of each shows over it.

| Seconds | What happens |
| --- | --- |
| 0 to 0.4 | the pose `extract-take` ends on, the shut vial in the left seat of the rack on the bench |
| 0.4 to 0.85 | the vial rises 112.5 units out of its seat, until its cap stands 2.6 units under the top of the frame. From 0.6 s, the tip of its foot out of the rack, it comes 48 units to the right, to the middle of the frame |
| 0.85 to 1.95 | the vial is carried 220 units to the right and the camera follows it, which holds the vial where it is in the frame. Until 1.5 s it rises 20 units more, and the camera with it |
| 2.1 to 3.55 | the scanner reads the code of the balance. The vial waits over the seat of the rack on the pan, the tip of its foot 0.5 units above the outline of the upper plate. The frame shows the balance 20 units above its close shot, the feet of the balance under its lower edge |
| 3.6 to 4.1 | the vial comes down 57.5 units into the rack, and the camera comes down to the close shot of the balance |
| 4.1 to 4.65 | the pan gives 3 units under the rack and the vial and comes back to where it rests, and the line of the display swings and lies level |
| 4.8 to 5.12 | the check pops |

The scene opens on what `extract-take` leaves, which a test holds it to, the vial as far from its rack, full to 0.367 of its depth of an extract tinted as much by the same paint, its cap shut under its strap, and the rack where the frame of `extract-take` holds it. Four more tests hold the vial and the camera still while the code is read, with the vial whole in the frame above the rack, the pan still until the vial hangs in the rack, the vial hung on the pan as high over the foot of the rack as on the bench when the scene ends, and the extract in the foot of the vial all the way.

Measures of the join, on frames of headless Chromium at 720 pixels square, counting a pixel whose channel is more than 40 of 255 apart. A frame of `extract-take` that holds its last pose and the first frame of this scene differ in the check of `extract-take` and in 74 pixels along the strap of the cap, the largest 72 of 255 apart. At 240 pixels none is more than 12 of 255 apart outside the check.

The extract states the `gravity` of `wet-grind`, 30000 units a second squared, in the vial and in the tip of the pipette, as the ethanol of the grinding vial does. `extract_weigh_keeps_the_extract_in_the_foot_of_the_vial` holds that at no instant the extract leaves the foot of the vial bare or reaches more than a ninth of the depth of the vial over where it rests.

The join from L12, which was open on the clip, Luca approved on 2026-12-12 on the playlist clip `freezer-to-balance-to-the-deep-freezer.mp4`.

## L14 and L15, the extract put away

Luca's words of 2026-12-11, on the choice of one playlist from L1 to L13. "Consider we still lack the putting the vial in its container and the container in the fridge". The procedure so ends with two more scenes, and the playlist ends on the second.

What stands already, read on 2026-12-11.

| Thing | Where it stands |
| --- | --- |
| the two procedure kinds | `asset-procedure-schema` has `storage`, with the slots `stored_asset` and `stored_into`, and `freezing`, with the slots `frozen_container` and `frozen_with` |
| the same two steps for the tube | `box-preserve` puts the tube into its box and `box-freeze` the box into the freezer, in the playlists of the collection |
| a freezer of the extracts | `EXTRACTS` of `aps-animations/src/scenes/freezer.rs`, the drawing `deep-freezer` with the view `shelved-shut` of the box of vials on its shelf. `vial-box-retrieve`, the first scene of `freezer-to-cloud`, takes that box out of it |
| a vial box seen from above | the drawings `open-vial-box` and `vial-box-empty`, with places 22 units apart that hold the vials of the injection, `vial-top` from above and `aliquot-vial` from the side |
| the vial of L12 and L13 | `extract-vial` with the parts `body`, `cap` and `strap`, a vial with a pointed foot, 73 units tall with its cap. No drawing shows it from above |

Settled by Luca on 2026-12-11, by `ask`.

| Point | Answer |
| --- | --- |
| the container of L14 | the vial box of the injection scenes |
| the fridge of L15 | the one upright freezer, "I believe the freezers are the same asset no?". `freezer` and `deep-freezer` are one drawing with one door, and differ in the reading of the display, −70° and −80° |
| the reading of L15 | "that number is always configurable, is it not? Use 80 for now". L15 plays on `deep-freezer`, the freezer `EXTRACTS` |

The reading and `svgoat`. The engine fills values a scene names. A scene states a placeholder with a key, such as `freezer.temperature`, on an anchor of an instance, the values come at the build, and the engine draws the value as text through the drawing `lcd`, `dial` or `tag`. The scenes here state no placeholder. Luca chose the cut signs over a font. Each sign, built from lines and arcs, is a drawing of its own, `sign-0` to `sign-9`, `sign-h`, `sign-minus` and `sign-degree`, with an anchor `next` where the sign after it starts. A scene takes the values from the app through `Displays` of `aps-animations/src/displays.rs` and lays the signs of each value from an anchor of the display, `reading` on the freezers and `cold` and `time` on the freeze dryer, inside a `reading` that draws nothing and grows about their middle. `Displays::default()` reads −70° on the freezer, −80° on the deep freezer, −70° and 24h on the freeze dryer, the values the scene files hold.

Open, for the storyboards. How the vial goes into the box and from where the box is seen, the drawing of `extract-vial` for its places, and which codes the two steps read.

The playlist is assembled up to L13 first and takes the two scenes as they are composed.

### The storyboards of L14 and L15, a draft on stills

Three storyboards of each scene stand on `plans/animations/style/options/extract-store-storyboards.png` for L14 and on `extract-freeze-storyboards.png` for L15, and the points they leave open on `extract-store-point-stills.png` beside them. `/mnt/nvme/scratch/luca/collection-engine/lab/store.py` writes the three sheets. The stills are drawn by hand, with the vial box of `plans/animations/style/lcms_forms.py`, open from above, cut open from the front and shut, the freezer of `style_sheet.py` reading −80°, and the extract vial and the balance as the sheets of L13 draw them.

L14 puts the shut vial into the first place of the box, A1.

| Row | Storyboard of L14 |
| --- | --- |
| A | the box from above, as the injection scenes show it. The scene opens on the pose `extract-weigh` ends on, the vial rises out of the rack on the pan and its code is read from its side, it turns its cap up while the box comes in, it goes into its place and the mark of the place beats, and the check pops over the open box |
| B | the box cut open from the front, pose for pose as `box-preserve` plays the tube. A cut to the open box with the vial over it, the code of the box is read, the vial comes down into its place, the lid comes down, and the check pops over the shut box |
| C | from above as A, with no reading of the vial, then the box seen from the front. The lid comes down, the code of the box is read on its front, and the check pops over the shut box |

What the rows of L14 cost. A and C play the turn `vial-place` plays, from the side of the vial to its cap, and need the drawing of the extract vial from above, which point P chooses. A ends on the open box and shows no lid, so the shut box of L15 comes after a cut. B opens with a cut and never shows which place of the nine by nine the vial takes. In B the vial stands at 0.22 of its drawing, 26 units tall with a code 4.4 units square, in a box drawn 205 units wide. C changes the view inside the scene, from above to the front, between the vial in its place and the lid.

| Row | Storyboard of L15 |
| --- | --- |
| A | a cut to a held shot of the deep freezer, pose for pose as `box-freeze` plays the box of the tubes. The box waits beside the open freezer, the code of the freezer is read, the box goes onto the upper shelf, the door swings shut, the flakes come and the check pops |
| B | the scene opens on the shut box as L14 leaves it, the camera draws back and the freezer comes in from the left. From there as A |
| C | the held shot of A, and the camera closes in 2.2 times on the upper shelf while the box lands, then draws back for the door |

What the rows of L15 cost. On the shelf the shut box stands at 0.18 of its drawing in A and B, and at 0.4 in the close shot of C. B needs L14 to end on the shut box seen from the front, which its rows B and C do. After row A of L14, the open box from above, B has no pose to open on.

| Point | Stills |
| --- | --- |
| P, the extract vial seen from above, in its place | P1, a plain cap. P2, the cap with the strap of its hinge. P3, the cap with its strap and its tab. P4, the cap of the vials of the injection |
| K, which code L14 reads | K1, the vial, from its side before it turns. K2, the box, on its front. K3, the vial, then the box. K4, none |
| F, which code L15 reads | F1, the freezer, as `box-freeze` reads it for the box of the tubes. F2, the box, close, then the freezer. F3, none |

What stands behind the points. The cap of P is 14 units across, as the caps of the injection vials, and the rows draw P2. The step `storage` names the vial in `stored_asset` and the box in `stored_into`, and the step `freezing` names the box in `frozen_container` and the freezer in `frozen_with`. The box seen from above shows no code, so K2 and K3 need the box on its front, which rows B and C of L14 show. K1 and K3 need the vial from its side, which rows A and C show as it leaves the balance.

Luca chose on 2026-12-12, by `ask`, row C for L14, row B for L15, and the points P2, K2 and F1. L14 opens on the pose `extract-weigh` ends on, the vial rises off the balance and turns its cap up, it goes into place A1 of the box seen from above, drawn as a cap with the strap of its hinge, then the box is seen from the front, its lid comes down and the scanner reads the code on its front. L15 opens on that shut box, the camera draws back until the freezer stands in the frame, the scanner reads the code of the freezer, the box goes onto the upper shelf and the door swings shut. Neither scene reads the code of the vial, and L15 does not read the box.

L14 is named `extract-store`, after the extract and its step, and L15 `vial-box-freeze`, after the box it moves and `vial-box-retrieve`, which takes that box out again. Luca chose both names on 2026-12-12, by `ask`.

### `extract-store` and `vial-box-freeze`, composed

Composed on 2026-12-12 in `aps-animations/src/scenes/extract_store.rs`, 7.02 s, and as `vial_box_freeze` of `aps-animations/src/scenes/box_freeze.rs`, 6.45 s. `plans/animations/collection/proof/extract-weigh-to-the-deep-freezer.mp4` plays `extract-weigh` and the two scenes as the playlist joins them, from 109.47 s of the playlist to its end. Luca approved the two scenes on that clip.

Four drawings are new, all exported from `plans/animations/style/lcms_forms.py` by `plans/animations/collection/export_assets.py`.

| Drawing | What it shows |
| --- | --- |
| `extract-top` | the extract vial from above, P2, a cap 14 units across with the strap of its hinge to its right |
| `vial-box-front/body` | the body of the vial box from its front, 176 units by 66, with a code plate 24 units square |
| `vial-box-front/lid` | the lid of the vial box from its front, 188 units by 34 |
| `packed-vial-box` | the body under its lid, the shut box of L15 |

`extract-store` holds the balance, the rack and the vial as `extract-weigh` states them, and the box `vial-box-empty` of the injection scenes 260 units to the right of the close shot of the balance, which keeps each out of the frame of the other. The mark of place A1 and the vial seen from above ride the box. The box seen from its front stands at 228 / 188 of its drawings, `WIDE` of `extract_store.rs`, with its strokes at that size, so its lid is as wide as the box seen from above, 228 units.

| Seconds | What happens in `extract-store` |
| --- | --- |
| 0 to 0.4 | the pose `extract-weigh` ends on, the shut vial in the rack on the pan |
| 0.4 to 0.9 | the vial rises 57.5 units out of the rack and the camera 20 units with it, to the frame in which `extract-weigh` shows the vial waiting. The pan springs up and comes back to where it rests, and the line of the display swings and lies level |
| 0.95 to 1.25 | the vial turns from its side to its cap about the middle of its body. Its cap from above is as wide as its cap from the side, 2.83 times the drawing `extract-top` |
| 1.3 to 2.1 | the camera travels 260 units to the open box seen from above, and the vial with it, to over place A1, where it stands at 1.5 times its drawing |
| 1.5 to 2.2 | the mark of A1 pops until 1.82 s, beats to 1.3 times its drawing at 2.0 s and is back at its size |
| 2.15 to 2.4 | the vial comes down into A1, to the size of its drawing |
| 2.85 to 3.25 | the box turns from its top to its front |
| 3.3 to 4.5 | the lid comes in from the top right, turned by 6 degrees, hovers, comes down level onto the body, and the body gives under it |
| 4.65 to 6.1 | the scanner reads the code on the front of the box |
| 6.2 to 6.52 | the check pops |

`vial-box-freeze` plays the beats of `box-freeze` 0.95 s later, on the deep freezer of `EXTRACTS` with the view `shelved-packed` of the box of vials at 0.18 of its size, which `STOWED` of `freezer.rs` states. `frozen` of `box_freeze.rs` composes both scenes.

| Seconds | What happens in `vial-box-freeze` |
| --- | --- |
| 0 to 0.4 | the shut box as `extract-store` leaves it, the camera on the box at 6.74 times, which shows the box at `WIDE` of its drawing |
| 0.4 to 1.3 | the camera draws back, on the box until it shows it at 1.8 times at 0.9 s, then to the frame of the freezer, the box beside the open door |
| 1.45 to 2.9 | the scanner reads the code of the freezer |
| from 3.05 | the box draws back, slides onto the upper shelf and drops level |
| from 4.05 | the door swings back, comes round and slams, the three flakes come and the check pops |

Eight tests of `aps-animations/tests/fixtures.rs` hold the two scenes.

| Test | What it holds |
| --- | --- |
| `extract_store_opens_as_extract_weigh_ends` | the vial, the rack, the pan and the balance stand as far from each other, the extract as high and as tinted, the cap shut under its strap, and the camera on the same frame |
| `extract_store_turns_the_vial_over_where_it_waits` | the vial from above first shows inside what the vial spans from its side, whole in the frame and clear of the rack |
| `extract_store_sets_the_vial_in_the_place_its_mark_shows` | when the box starts to turn the vial stands on the mark of A1 at the size of its drawing, the mark showed before the vial came down, and the frame holds the box whole |
| `extract_store_shuts_the_box_before_its_code_is_read` | the lid, the body and the camera hold still while the line of the scanner goes down inside the front of the body, and the scene ends with the lid level on the body and the check whole in the frame, clear of the box |
| `extract_store_keeps_the_width_of_the_box_as_it_turns` | the lid that shuts the box ends as wide as the box seen from above opens, over the same middle |
| `vial_box_freeze_opens_as_extract_store_ends` | the shut box spans of its frame what the body and the lid span of the last frame of `extract-store`, and neither the freezer nor its door shows |
| `vial_box_freeze_draws_back_before_the_code_of_the_freezer_is_read` | the box stays whole in the frame while the camera moves, and the camera holds the frame of the freezer while the code is read, the box beside it |
| `vial_box_freeze_ends_with_the_box_where_vial_box_retrieve_finds_it` | the box and the door end as far from the freezer as `vial-box-retrieve` opens with them, the door as shut |

Measures of the two joins, on frames of the playlist from headless Chromium at 720 pixels square, outside the corner that holds the check. The switch into `extract-store` falls between the frames of 115.267 s and 115.3 s, and the switch into `vial-box-freeze` between those of 122.567 s and 122.6 s.

| Join | Pixels more than 40 of 255 apart | Pixels more than 12 apart | Largest | Where |
| --- | --- | --- | --- | --- |
| into `extract-store` | 675 | 1947 | 97 | the outline of the vial, its cap and its code |
| into `vial-box-freeze` | 1377 | 6272 | 54 | the outline of the box and of its code |

No drawing moves at either join. The states `extract-weigh` ends in and `extract-store` opens in print the vial, its cap and its strap alike, and the two scene files draw them with the same shapes. Chromium draws the vial softer while it carries the opacity keyframes of the `flip` that later turns it over. With those keyframes taken out of the scene file, the first frame of `extract-store` has no pixel more than 12 apart from the last of `extract-weigh`. At the second join the edges of the box are drawn with different antialiasing on the last frame of `extract-store` and on the first of `vial-box-freeze`, where the camera shows a box drawn at 0.18 of its size 6.74 times as large. The four edges of the box stand within 0.25 of a pixel of where `extract-store` leaves them.

`vial-box-retrieve` of `freezer-to-cloud` opens on the drawing `shut-vial-box`, the view `shelved-shut` of the box of vials, which shows the box with no code on its front. `packed-vial-box` shows the code, 4.3 units square on the shelf.

## The playlist of the lab scenes, what stands in its way

Read on 2026-12-11, on Luca's choice of one playlist from L1 to L13. `svgoat` builds a playlist of `plans/animations/collection/playlists.toml` from the scene files of `collection/scenes/`, on its standard registry. `packet-return`, `vial-clamp`, `vial-grind`, `ethanol-dose`, `wet-grind`, `centrifuge-spin`, `extract-take` and `extract-weigh` have no scene file, and the scenes of `aps-animations` play motions the standard registry lacks, `give` and `weigh` of the balance among them. No entry of `playlists.toml` can name them, so `freezer-to-balance` ends on `fraction-weigh` there.

`SequenceBuilder` of `svgoat` joins scenes composed in Rust with the same entries, a camera move, a reframing with its fades, or a cut. The reading of an entry of `playlists.toml` is private to the binary of `svgoat`.

Settled by Luca on 2026-12-11, by `ask`, "Agent writes the playlist in Rust". The app composes its scenes in Rust, as D10 of `plans/collection-animations.md` says, and joins them there.

### The playlist, built

`freezer_to_balance` of `aps-animations/src/playlists.rs` joins the seventeen scenes from `box-retrieve` to `vial-box-freeze`, 136.46 s. Luca approved the other sixteen on `plans/animations/collection/proof/freezer-to-balance-to-the-deep-freezer.mp4`, which plays them once, and `packet-return` with its two joins on `packet-return-l5-to-l7.mp4`.

Its first six scenes are entered as `freezer-to-balance` of `playlists.toml` states, which the test `lab_playlist_enters_its_first_scenes_as_the_playlist_file_states` reads from that file. `balls-drop` is entered as the section of `packet-return` states. Every other later scene is entered on the frame it opens on, after the check of the scene before fades over 0.2 s, the form of the entry of `tube-dried`. `vial-grind` follows `vial-clamp`, which ends with no check, on a cut. The test `lab_playlist_states_every_join_and_fades_every_check` holds that `svgoat` bridges no join with a fade of its own and that no check is left when a scene is entered.

| Scene | Opens at, s | How it is entered |
| --- | --- | --- |
| `packet-return` | 42.77 | on the frame it opens on, once the check of `fraction-weigh` has faded |
| `balls-drop` | 50.19 | the camera glides from the capped tube back to the vial over 0.7 s, once the check of `packet-return` has faded |
| `vial-clamp` | 56.51 | on the frame it opens on, once the check of `balls-drop` has faded |
| `vial-grind` | 64.81 | on a cut, on the frame `vial-clamp` ends on |
| `ethanol-dose` | 68.93 | on the frame it opens on |
| `wet-grind` | 80.48 | on the frame it opens on, the vial open under the spout |
| `centrifuge-spin` | 91.80 | on the frame `wet-grind` ends on, from which the vial is carried from the mill to the centrifuge, the camera with it |
| `extract-take` | 104.95 | on the frame `centrifuge-spin` ends on, from which the camera goes to the bench with the vial |
| `extract-weigh` | 116.77 | on the frame it opens on |
| `extract-store` | 122.69 | on the frame it opens on, the close shot of the balance |
| `vial-box-freeze` | 130.01 | on the frame it opens on, close on the shut box |

What Luca saw on the clip of 2026-12-11, and what answers each point.

1. A glitch just after the ethanol is poured. It was the first frame of `wet-grind`. At 73.10 s and 73.17 s of the clip, the tenth of a second the join holds that frame, the ethanol stood 14 units of the drawing of the vial lower than `ethanol-dose` leaves it and the upper ball showed no paper outline. `svgoat` drew a liquid at 0 s without the bodies at rest in it, which `upstream/svgoat-liquid-starts-level-without-the-bodies-at-rest-in-it.md` holds with its reproduction. Luca saw it again on the second clip and asked for the fix the same day, which <https://github.com/LucaCappelletti94/svgoat/pull/124> carries, merged at `88fcef1` on 2026-12-12. The lock holds `9c3e011`, two commits later. On the frames of the playlist, 30 a second at 720 pixels, the top of the ethanol stands on one row of pixels from 72.67 s to 73.50 s.
2. Spikes during the wet grind. The ethanol went to the cap at every stroke of the shake. It states a `gravity` of 30000 and stays in the foot of the vial.
3. The cap skipped from shut to open. The caps of `ethanol-dose`, `wet-grind` and `extract-take` each swing over 0.6 s on `SWAY`.
4. The cap open before the ethanol is poured. `ethanol-dose` swings the cap back while the rack waits clear of the spout and ends open, and `wet-grind` shuts it once the rack has slid the vial out.
5. The continuity from the centrifuge to the extract. `extract-take` opens on the frame `centrifuge-spin` ends on and carries the vial to the rack, the camera with it.
6. The continuity from the wet grind to the centrifuge, which he named on the second clip the same day. `centrifuge-spin` opens on the frame `wet-grind` ends on and carries the vial from the mill to the centrifuge, the camera with it. The ethanol stands as high in `centrifuge-spin` and `extract-take` as the balls raise it in `wet-grind`.
7. The cap of the tube, which he named on the third clip on 2026-12-12. `packet-weigh` unscrews it with `cap-off`, as the section of L5 states. On the fourth and fifth clips he found the unscrewing still odd. The ribs of the capped tube of the scenes before stand where `packet-weigh` draws them, so no rib moves at the join, and the cap turns a fifth of a turn, slowly enough for the eye to follow its ribs, here and in `tube-scan`.
8. A gap between the ethanol and the foot of the vial while the vial travels to the centrifuge, which he named on the fourth clip the same day. For one frame at 87.48 s the foot of the vial showed bare under the ethanol, which swung up both walls. The ethanol of `centrifuge-spin` and `extract-take` states the `gravity` of `wet-grind` and stays in the foot of the vial, as the section of `centrifuge-spin` states.
9. A hollow at the foot of the extract vial while it is carried to the balance, which he named a cavitation on the clip of 2026-12-12. Under the `gravity` of 4000 that `svgoat` gives a liquid, the extract ran up the left wall of the vial at 110.15 s and 110.22 s and left its foot bare. The extract states the `gravity` of `wet-grind` and stays in the foot of the vial, as the section of `extract-weigh` states.

Open, Luca's to choose. The name of the playlist, which ends in the deep freezer.

## Three changes Luca asked for on 2026-12-10

Luca asked for them on the playlist clip `freezer-to-balance-with-balls-pose-of-rest.mp4`. Each is composed, shown on a clip and approved before the next.

### C1, the fragments low in the filter

Luca's words. "The sample fragments should not be that high in the coffee filter, should likely be almost entirely hidden inside it and the pincer should be shown go inside the coffee filter to take the samples out."

Approved by Luca on 2026-12-10, on `plans/animations/collection/proof/fraction-weigh-pieces-in-the-filter.mp4` and on `freezer-to-balance-pieces-in-the-filter.mp4`, the playlist once through in 50.25 s. Section L6 states the scene.

### C2, the dry ice as grains, and none after the field

Luca's words. "The dry ice blocks should be modelled as discreet grains, which we can now actually model completely in svgoat I believe, maybe be smaller, and I do not believe it makes any sense to expect the dry ice to be in the box when it is taken out of the fridge. Most likely, the dry ice has almost completely evaporated by the time the box is placed in the fridge and I doubt it is good practice to show it as present in the box at that point."

Approved by Luca on 2026-12-10, on `plans/animations/collection/proof/box-preserve-dry-ice-grains.mp4`, `tube-retrieve-no-dry-ice.mp4`, `site-to-box-dry-ice-gone-in-the-join.mp4` and `freezer-to-balance-box-with-no-dry-ice.mp4`.

The dry ice. In `box-preserve` the dry ice is the instance `ice`, a mass of 100 grains `inside` the box, each drawn by the asset `dry-ice-grain`, a disc of radius 3 in ink with a paper edge of 1.6 units, at 0.86 to 1.14 of that size. Luca chose the grain on `plans/animations/style/options/dry-ice-grain-sizes.png`, row D. A grain is 3.6 units in radius in the frame, and under 2 units there the engine draws grains as one powder. The asset `box` states its room as `inside`, the box and the tube state `Mechanics`, and the tube, moved by its keys, pushes aside the grains it lands on. `HEAP` of `aps-animations/src/scenes/dry_ice.rs` states where each grain lies at rest, so the grains lie still until the tube lands, which the test `box_preserve_lays_the_tube_on_dry_ice_at_rest` holds. The cast tile of the style sheet draws the grains from the scene file.

After the field. `box-freeze`, `box-retrieve` and `tube-retrieve` show a box with no dry ice. The tube lies on the floor of the box, 33.5 units under where it lies on the grains, the paper edge of its cap on the floor. In `tube-retrieve` the tube lifts 4.5 units as it rocks, which keeps the edge of its cap on the floor, and rises 33.5 units more than it falls in `box-preserve`.

The join. In the playlists `site-to-box` and `site-to-box-labelled` the join into `box-freeze` stands for the way from the field to the lab. Over the first 0.2 s of its camera move the grains and the tube fade out while the box of `box-freeze` fades in with the tube on its floor, and the box, the plate and the lid of `box-preserve` fade out from 0.2 s to 0.4 s. A join fades and moves the camera and moves no instance, so the tube dissolves onto the floor.

### C3, the wall of the Falcon tube as thick as the tube is shown large

Luca's words. "The border width of the falcon containet should mantain consistency proportional to the zoom, while currently it grows too much when it is small."

Approved by Luca on 2026-12-10, on `plans/animations/collection/proof/strokes-follow-size-stills.png`, `freezer-to-balance-strokes-follow-size.mp4`, `site-to-box-tube-strokes-follow-size.mp4` and `vial-clamp-strokes-follow-size.mp4`.

The strokes. The Falcon tube, the grinding vial and the steel balls draw their lines in proportion to the size they are shown at, under their `scale` and under the zoom of the camera. Luca asked it of the balls on 2026-12-11, whose paper outline kept its width beside a vial at 0.62 of its drawing, and the test `steel_balls_draw_their_lines_in_proportion` holds it in the six scenes that show them. Every other drawing keeps F16 of `plans/animation-style.md`, the line weights constant in the frame. An instance states it with `strokes_follow_size`, which `svgoat` holds from `0826f71`. `upstream/svgoat-instance-strokes-follow-its-size.md` holds the request that brought it.

The tube. `loaded_tube` of `aps-animations/src/scenes/mod.rs` states it for the tube of `box-preserve`, `tube-retrieve`, `tube-dry` and `tube-dried`, which stands at 0.48 of its drawing and draws its wall of 8 units at 0.48 of that width, 3.84 units. The tube and its cap state it in `tube-scan` and `packet-weigh` too, where they show whole and the camera stays at a zoom of 1, so both scenes draw as they do without it. The packet in the tube of those two scenes keeps its widths. With the packet following the size as well, `svgoat` warns `SeamDifference`, 0.0138, on the join from `leaf-wrap` into `tube-scan`.

The vial. `hung` of `aps-animations/src/scenes/vial.rs` states it for the vial, its two straps and its cap, which hang at 0.62 of their drawings in `fraction-weigh` and `balls-drop`, and the strap and the cap that ride the vial state it in `vial-clamp`. The balls and the pieces in the vial keep their widths. `balls-drop` raises 3 `OutOfBounds` warnings, none of them on the cap of the vial.

The packed box. `box-freeze` and `box-retrieve` draw the asset `box` shut with the tube inside it, the box of C14 shrunk with its strokes to 0.4167 of its size, the exception to F16 that `plans/animation-style.md` states. Its tube is drawn shrunk with its strokes as well, so its wall is 1.6 units on a tube at 0.2 of its drawing. Luca chose it on 2026-12-10 and approved it on `plans/animations/collection/proof/packed-box-tube-in-proportion-stills.png`, `site-to-box-packed-box-tube-in-proportion.mp4` and `freezer-to-balance-packed-box-tube-in-proportion.mp4`. The freezer of the samples states `strokes_follow_size` for the box, which keeps its lines in proportion under the zoom of a camera, as in the joins from `box-preserve` and into `tube-retrieve`. The deep freezer of the vials does not state it.

## Open points

Left for the storyboards.

1. Which temperature the display of the freeze dryer reads in L3, and where the app takes the duration from. Luca chose that the scenes read the values the app gives, under "The reading and `svgoat`". The schema names 259,200 s as the default duration of freeze-drying, 72h.
2. How the balance B2 reads with no numerals, since F11 of the style forbids them. Luca chose a line that swings and lies level, under "L5, the packet on the balance".
3. Whether L4 is a scene of its own or the last beats of L3. Luca chose a scene of its own, under "L4, the tube out of the freeze dryer".
4. Where the caps go, the vented cap of the tube after the freeze dryer and the caps of the two vials. Luca chose both, under "L5, the packet on the balance". The vented cap leaves by the top of the frame, and the caps of the vials stay on their hinge.
5. In which scenes the codes of the two vials are scanned. Each vial carries its code on its side, above what it holds. Luca chose L6 for the grinding vial, under "L6, the fraction into the grinding vial", and L12 for the extract vial, before the pipette comes, with row A of its storyboard.
6. What happens to the rest of the packet after L6, which the description does not name. Luca chose on 2026-12-12 that the filter folds up with the rest and goes back into the Falcon tube, under "The rest of the packet back into the Falcon tube, between L6 and L7", whose own open points remain. The pellet after L12 leaves the frame with the grinding vial, P3 under "L12, the extract off the pellet".
7. Whether the lab playlist follows `box-freeze` of the collection. The lab scenes form one playlist, `freezer-to-balance`, which Luca chose on 2026-12-11. It holds L1 to L15, and he approved it on its clip on 2026-12-12.
8. How the rack of two plates and the code share the side of a vial. On the stills of the forms the upper plate of the rack covers the top of the code. The storyboard of L6 draws the code 12 units lower on the vial, clear of the plate, which Luca approved on the playlist clip on 2026-12-12.
9. The colours of the grinding vial and of the extract vial. Luca chose on 2026-12-12, on `plans/animations/style/options/vial-tones.png` and `vial-tones-deuteranopia.png`, the grinding vial in `second` and the extract vial in `third`, a teal of its own. Neither can be `accent`, since the grinding vial meets the blue packet in L6 and the extract vial stands in the blue box in L14, and they cannot share one tone, since both stand in the rack in L12. `GRINDING_VIAL_TONE` and `EXTRACT_VIAL_TONE` of `plans/animations/style/style_sheet.py` state them.
10. How many values the time of L3 shows while it counts up. Luca chose five, under "L3, the tube into the freeze dryer".
11. How the pointed foot of the tube stands on the base of the freeze dryer. Luca chose a rack of two plates, under "L3, the tube into the freeze dryer".
12. The joins from L2 to L3, from L3 to L4 and from L4 to L5. Luca chose or approved each, under "L3, the tube into the freeze dryer", "L4, the tube out of the freeze dryer" and "L5, the packet on the balance", and all stand in `freezer-to-balance`.
13. The size of the open filter in L6. Luca chose a camera that closes in 1.57 times while the packet unfolds and pulls back with the piece, under "L6, the fraction into the grinding vial".
14. The two scenes after L13, the extract vial into its box and the box into the deep freezer. Luca chose their storyboards and their names, under "L14 and L15, the extract put away", and approved both on their clip.
15. Where the playlist of the lab scenes is stated, under "The playlist of the lab scenes, what stands in its way".

## Order of work, each step on Luca's word

1. Settle the questions of the scene list. S1 to S5 hold Luca's answers.
2. Draw the forms of the instruments as stills for Luca's choice. He chose every row.
3. Storyboard and animate the scenes in the order of the procedure, each approved on its clip.
4. Assemble the playlist with its joins.
