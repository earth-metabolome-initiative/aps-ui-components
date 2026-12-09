# Collection animations

Goal. Every step of the basic field collection template shows a short animation composed from standard drawings and standard choreographies, so a template built from existing asset models and typed child templates gets its animations with no drawing or UI work. Generic drawings, motions and engine features go upstream into `svgoat`. APS keeps the domain drawings and the table that maps the procedure model onto scenes.

Status. Planning. Decisions D1 to D15 are settled with Luca. Look and motion follow `plans/animation-style.md`. The section "First composite" defines the first playlist to build. Its engine project is `plans/animations/collection/`. Its scenes play the leaf cut with scissors, the leaf cut with a scalpel, the sample photo, the ecosystem photo, the label photo, the detail photo and the wrap of the leaf, all of which Luca approved. The scene list and the inventories are drafts for the storyboard review. The section "Waiting on" lists the dependencies outside this repository.

Sources. The stakeholder document "Field Collection Procedure — Steps and Data Model Requirements" (C0 to C14, basic column), `plans/sampling-procedures.md` in `asset-procedure-schema`, the basic template built there in `tests/behaviour/field_collection.sql`, `svgoat` at `3df0646` with a five-scene probe project in `/mnt/nvme/scratch/luca/collection-probe/` built with the `svgoat` CLI (contact sheets `sheet1.png`, `sheet2.png`, `sheet3.png`), `svgoat` at `9fa35d6`, the tip of its branch `camera`, exported to `/mnt/nvme/scratch/luca/svgoat-tip` with its CLI built at `/mnt/nvme/scratch/luca/svgoat-tip-target/release/svgoat`, `svgoat` at `a1280a0`, exported to `/mnt/nvme/scratch/luca/svgoat-a1280a0` with its CLI built at `/mnt/nvme/scratch/luca/svgoat-a1280a0-target/release/svgoat`, `svgoat` at `b053f79`, exported to `/mnt/nvme/scratch/luca/svgoat-b053f79` with its CLI built at `/mnt/nvme/scratch/luca/svgoat-b053f79-target/release/svgoat`, `svgoat` at `9d80199`, exported to `/mnt/nvme/scratch/luca/svgoat-9d80199` with its CLI built at `/mnt/nvme/scratch/luca/svgoat-9d80199-target/release/svgoat`, and `svgoat` at `4cf07a5`, the commit of D13, exported to `/mnt/nvme/scratch/luca/svgoat-4cf07a5` with its CLI built at `/mnt/nvme/scratch/luca/svgoat-4cf07a5-target/release/svgoat`.

## Decisions

| # | Decision |
| --- | --- |
| D1 | Drawings are rows of their own table (SVG and description). An asset model references a drawing, and a model without one takes its parent's along `parent_model_id`. The client composes scenes at run time, provided composition stays cheap. |
| D2 | Animations convey meaning, with few elements and each one animated well. A slide deck of translations is the failure to avoid. Tools act without a hand. A hand is drawn only where the meaning needs it. |
| D3 | Colours come from a role palette fed by the app's theme tokens. |
| D4 | C4 has no scene for now. Its later scene is a sun and a storm cloud, both generic `svgoat` drawings. |
| D5 | The first batch covers dry ice, liquid nitrogen and silica. |
| D6 | An animation appears in two places. The template shows the whole playlist start to finish, and each step shows its own scene. A user setting hides animations. |
| D7 | The `svgoat` session receives the full gap list. |
| D8 | C1 and C2 share one scene, arrival and position. |
| D9 | A step scene loops. A tap starts and pauses it. |
| D10 | The app composes a scene from the template and from what the performer records. The collected part of the plant, the tool in the slot and the coolant each change the scene, and one drawing of the whole plant serves every part. |
| D11 | The first composite plays one sample of the basic template from C5 to C14, a leaf cut with a scalpel and kept in a polystyrene box with dry ice. |
| D12 | The transport vessel is the polystyrene box, whatever the coolant. |
| D13 | The first composite is built on `svgoat` at commit `b31e20a`, the head of `main` on 2026-12-06, as a project of scene files and drawings in this repository under `plans/animations/`. |
| D14 | Scenes that share a framing meet pose for pose. Where a thing carries over into another framing, the camera follows it. Where nothing carries over, the scenes join by a fade through paper. |
| D15 | A close shot frames its subject so that nothing of the wider shot stays cropped at an edge. The wrap opens with the filter at 1.12, which is 1.81 times its size in the cut. |

## Mapping between APS and svgoat

| APS | `svgoat` | Rule |
| --- | --- | --- |
| drawing row referenced by an asset model | asset (drawing with parts, states, anchors) | inherited along `parent_model_id` (D1) |
| template slot (`procedure_template_slots`) | scene instance | instance `id` is the slot name |
| typed child template (step kind, `table_name_id`) | choreography | one choreography per kind, written against slot roles, never against a concrete drawing |
| filling a slot with an existing asset by QR | `scan` choreography | plays before the choreography of the step that uses the slot |
| step of the root template | scene | a step whose child template is composite plays its leaves in order |
| step order | playlist | the per-sample loop is one playlist that repeats |
| asset model of the collected sample | a named part of a drawing | each collected part is an asset model that names the drawing `plant` and one of its parts, and that part carries its colour and leaves at its cut (D10) |
| step name and description | caption | captions stay off in the app, `StepPanel` already shows the name |

A choreography is the standard unit. It is a named function from roles to a list of `svgoat` steps, for instance `place-into(item, container)`. Templates are rows, so a scene is composed when the template is known, from its slots and step kinds. Hand-written scene files exist only in the probe.

## Standards

| Standard | Value |
| --- | --- |
| canvas | a square of 240 units, clipped, with no ground line |
| shots | `site` (wide, habitat and collector), `plant` (medium, organism left, work area right), `close` (the filter, the packet or the tube fills the frame, reached from `plant` by a camera move), `bench` (close, containers only) |
| stage marks | plant on the left, the filter mouth at `(138, 130)`, the check at `(214, 104)`, tools wait outside the top right corner, the marks of the other scenes come with their storyboards |
| flow | organism on the left, material travels left to right, tools enter from the top right and leave the same way |
| beat | `0.5 s`, every choreography is `enter` 1 beat, `act` 2 to 3 beats, `confirm` 1 beat, `hold` 1 beat |
| confirmation | the `done` check at the top right of the instance the step acted on |
| joins | scenes that share a framing meet pose for pose, the camera follows a thing that carries over into another framing, and a fade through paper joins scenes that share nothing (D14) |
| line | the constants of `plans/animation-style.md` |
| colour | the roles of `plans/animation-style.md`, each read from a theme token (D3) |

Motion quality (D2).

- A scene holds the roles of its choreographies and at most one indicator.
- Every act has anticipation, action and follow-through. The scissors open before they close, the stem recoils after the cut, the filter dips under the part it catches, the cap turns as it seats, the lid swings on its hinge.
- Travel follows an eased arc and settles on arrival.
- A change of shape plays as the change itself (snip, fold, hinge, the QR code drawing in). Cross-fades between states are reserved for screens.
- Tools act without a hand. No scene of the draft needs one, and the storyboard review decides per scene.

## Scenes of the basic template

Preparation procedures run before the trip. Scenes 3 and 4 run once per site. Scenes 5 to 12 form the per-sample loop.

| # | Step | Shot | Cast (role → drawing) | Choreographies | Beats |
| --- | --- | --- | --- | --- | --- |
| 1 | C0 Label containers | `bench` | container → `tube`, label → `qr-label` | `label` | blank label appears beside the tube, the code draws in, the label travels to the tube's `label` anchor and sticks, check |
| 2 | C0b Prepare transport box | `bench` | box → `box`, coolant → `dry-ice`, `silica` or `liquid-nitrogen` | `scan`, `place-into`, `cool` | beam sweeps the box code, coolant drops or pours into the open box, the cold indicator starts, check |
| 3 | C1 Arrive, C2 Geolocate | `site` | site → `habitat`, collector → `person`, position → `pin` | `arrive`, `geoposition` | collector walks in and stops, the pin drops at the collector's feet, rings spread from its tip, check |
| 4 | C5 Ecosystem photo | `site` | subject → `habitat` | `photograph` | viewfinder brackets close on the habitat, glint, photograph, check |
| 5 | C6 Sample photo | `plant` | subject → `plant` | `photograph` | the brackets close on the whole plant, flash, thumbnail, check |
| 6 | C7 Detail photo (advanced template only) | `plant` | subject → one feature of `plant`, in its own colour | `photograph` | the small brackets of C8 grow around one feature, flash, thumbnail of the feature, check. One variant per feature, on Luca's word, and the feature a step names selects its variant. The four he chose are the leaf to collect in green, the flower with its head in yellow, herbivory as a monarch caterpillar that eats the dark leaf, and refuge as a clutch of ladybird eggs under the dark leaf. The caterpillar chomps three times before the shot and each chomp opens a bite. The leaf, the flower and the eggs only sway with the plant. Their drawings stand on `plans/animations/style/options/detail-photo-candidates.pdf`, `plans/animation-style.md` holds their measures, and the section "First composite" holds the four scenes that play them. The stakeholder document lists the features flower, leaf, root, fruit, bark and other, so herbivory and refuge are new to its list (section "Waiting on"). Root, fruit, bark and other have no drawing of a detail photo |
| 7 | C8 Label photo (only with a label) | `plant` | subject → `name-plate`, beside `plant` | `photograph` | small brackets grow around the name plate, flash, thumbnail of the plate, check. With a label, C6 shows the plate beside the plant and its photograph holds both. No other scene shows the plate |
| 8 | C10 Pairing photo | `plant` | source → `plant`, tool → `scissors`, `scalpel` or `gouge`, container → `tube` with `qr-label` | `present`, `photograph`, `confirm` | the tool and the labelled tube settle beside the collected part, the brackets enclose the three, flash, one tick each for part, tool and code, check |
| 9 | C11 Cut | `plant` | source → `plant`, part → the collected part, tool → `scissors`, `scalpel` or `gouge`, catcher → `filter` | `harvest` | the open filter enters under the part, the tool closes on the stalk, the part drops into the filter, the stem recoils, the tool leaves, check |
| 10 | C12 Wrap | `close` | item → the collected part, wrapper → `filter` | `package` | a tap settles the part inside the filter, the top folds down twice, the left side folds over, the right side folds over, check |
| 11 | C13 Tube and scan | `close` | item → `filter`, container → `tube` with `qr-label`, closure → `vented-cap` | `place-into`, `seal`, `scan` | the tube waits below the packet, the packet tips and drops in while the camera travels down with it, the cap comes down, the scan line sweeps the code, check |
| 12 | C14 Preserve | `bench` | item → `tube`, container → `box` | `scan`, `place-into`, `cool` | the tube waits upright above the open box, a line of light sweeps the box code, the tube tips over as it drops and comes to rest lying on the dry ice, the lid comes down, the snowflakes start, check |
| 13 | Loop | none | none | `next-sample` | loop arrow, the playlist restarts at scene 4 or 5 |
| 14 | Freeze (no step of the stakeholder document) | none of the four, one held shot of the freezer with the box beside it | instrument → `freezer`, container → `box` as C14 leaves it | `scan`, `place-into`, `cool` | the box waits beside the open freezer, a line of light sweeps the freezer code, the box slides onto the upper shelf, the door swings shut and the freezer shakes, the snowflakes start, check |
| 15 | Retrieve (no step of the stakeholder document) | the shot of Freeze | container → `freezer`, asset → `box` as C14 leaves it | `scan`, `take-out` | the freezer stands shut, a line of light sweeps the freezer code, the door swings open and the freezer gives under the pull, the box slides off the upper shelf and rests beside the freezer, check |
| 16 | Clean the blade (a reminder of the stakeholder document, before C11) | none of the four, one held shot of the scalpel lying across the frame | tool → `scalpel`, wipe → `wipe`, solvent → `wash-bottle` | none of the table below, the scene is written as `tween` steps | a sheet of paper waits above the blade, the wash bottle tilts in and two drops fall onto the sheet, the bottle leaves, the sheet comes down onto the back of the blade and folds in two over it, the folded paper wipes the blade from the handle to the tip twice and is thrown away, three sparkles twinkle around the blade, check |

C3 and C9 are absent from the basic template. C4 has no scene (D4). The basic template built in `asset-procedure-schema` has no C7 either (P1 of its `field-collection-build.md`), so scene 6 plays only for the advanced template. The per-sample loop of the basic template is C6, C8 when a label exists, C10, C11, C12, C13 and C14, and C5 runs once per site.

Freeze is the step Luca asked for as "the missing step of the box being placed in a -70 degree freezer". The stakeholder document ends at C14 and holds no such step. Its data are those of the `freezing` procedure of `asset-procedure-schema` (`sql/shared-schema/004-shared-procedures/009-freezing-procedures/up.sql`), with the freezer in the slot `frozen_with`, the box as `frozen_container`, and `temperature_k`, whose default of 203.15 is −70 °C.

Retrieve is the step Luca asked for as "the opposite operation where the box is taken out of the freezer". Its data are those of the `retrieval` procedure of `asset-procedure-schema` (`sql/shared-schema/004-shared-procedures/017-retrieval-procedures/up.sql`), with the freezer in the slot `retrieved_from` and the box as `retrieved_asset`.

Clean the blade is the step Luca asked for as "the phase of cleaning the blade with a discardable piece of paper and ethanol before cutting the sample". The stakeholder document names tool cleaning between samples among its reminder procedures, each done, skipped or snoozed with the outcome recorded, and gives it no step of its own. `asset-procedure-schema` holds no procedure for it.

## First composite

One playlist that plays a sample of the basic template from the ecosystem photo to the box (D11). It is the first thing built on the engine of D13 and the first use of the joins of D14.

| Scene | Step | Framing | Join into the next scene |
| --- | --- | --- | --- |
| 4 | C5 Ecosystem photo | `site` | the camera closes in 1.98 times on the plant while the rest of the habitat fades |
| 5 | C6 Sample photo | `plant` | into C7, C8 or C10, the plant holds, what leaves fades out, then what the next scene needs fades in. Into Clean the blade, a fade through paper |
| 6 | C7 Detail photo, the flower and then herbivory, after C8 where the plant bears a label | `plant` | the same |
| 7 | C8 Label photo, only with a label | `plant` | the same |
| 8 | C10 Pairing photo | `plant` | fade through paper |
| 16 | Clean the blade | one held shot of the scalpel | fade through paper |
| 9 | C11 Cut | `plant` | the camera closes in 1.81 times on the filter |
| 10 | C12 Wrap | `close` | the camera follows the packet to the tube |
| 11 | C13 Tube and scan | `close` | the camera pulls back 2.1 times onto the tube above the open box |
| 12 | C14 Preserve | `bench` | the camera pulls back 2.4 times onto the box beside the freezer while the freezer fades in |
| 14 | Freeze | one held shot of the freezer | fade through paper, the playlist restarts at scene 5 |

Cast.

| Role | Drawing | State |
| --- | --- | --- |
| source and collected part | `plant`, part `leaf` | approved |
| tool | `scalpel` | approved, and so is the cut of a leaf with it in `plans/animations/style/leaf-scalpel-cut-motion.svg` |
| catcher and wrapper | `filter` | approved, and so is its fold in `plans/animations/style/leaf-wrap-motion.svg` |
| container | `tube` with `vented-cap` and a code plate | approved |
| vessel and coolant | `box` with `dry-ice`, with the cold cue | approved |
| subjects of C5 and C8 | `habitat`, `name-plate` | `habitat` approved in the clip `plans/animations/collection/proof/ecosystem-photo.mp4`. `name-plate` is the name plate on a post, Label 1 of `plans/animations/style/options/label-stake-candidates.pdf`, chosen by Luca over the hanging tag and the stick label. Luca keeps the plant in C8, since the plate alone lacks its context, and has a small viewfinder close on the plate (Frame 1 of `plans/animations/style/options/label-closing-candidates.pdf`). He has the plate stand in C6 and C8 only. It clutters the scenes where nothing acts on it, and a photograph of specimen and plate together is a step of the procedure. He approved both scenes in the clips `plans/animations/collection/proof/label-photo.mp4` and `plans/animations/collection/proof/labelled-sample-photo.mp4` |
| marks of a photograph | `bracket`, `glint`, `card`, and `fine-bracket` and `fine-glint` for a subject that stands among ink | the first three approved on the storyboard of C6, the two small ones in the clip of C8 |

The staging of the leaf gives a scalpel 12 units of room past the cut, its reach at the bite, which Luca chose. The flank of the stem lies 22.7 units past the cut of the leaf along the heading of the tool. A scalpel at its bite ends 5.0 units short of the stem. Set 3.3 units past its bite, its paper outline meets the stem, and set 6.7 units past its bite, the blade does. The handle ends 31.5 units inside the frame at the bite. `plans/animation-style.md` holds the measures of the proof and the two rooms Luca passed over.

Part and tool. Luca chose the leaf with a scalpel. The basic template collects `leaf tissue` and names no cutting tool, and the stakeholder document names scissors at C10.

| Alternative | What it gives up |
| --- | --- |
| leaf with scissors, whose cut is approved in `cut-motion.svg` | the tool Luca's collections use most |

Vessel. Luca answered "In the collections I have partaken in, the polystyrene box gets filled with the dewar of liquid nitrogen, or the dry ice or the silica. I suggest we use either the box with dry ice or silica". Of the two, the composite takes dry ice, which the basic template records (`polystyrene box`, `dry ice`, storage at 194.65 K) and whose box with pellets is an approved drawing. Luca was told and can switch it to silica.

| Alternative | What it gives up |
| --- | --- |
| a dewar with liquid nitrogen as the vessel | what Luca's collections do, where the box is the vessel |
| the box with silica | the coolant the basic template records, and a drawing, since silica has none |

Engine. The composite is built on `svgoat` at `b31e20a`, the head of `main` on 2026-12-06, which holds the joins of its pull requests #32, #33, #34 and #37 and the stroke widths of #38, on Luca's word. Its CLI builds in 24 s. The 17 scenes of `plans/animations/collection/` were written and approved on `9fa35d6` and build on `16578bc` as they are written. The 17 built scenes are equal byte for byte on `a1280a0`, `b053f79`, `9d80199` and `4cf07a5`, and every frame of every scene, 2,759 frames of 720 pixels square at 30 frames per second over the whole of each loop, is equal pixel for pixel on `9fa35d6`, `a1280a0`, `b053f79` and `9d80199`, so each measure of a replay against its rig below holds on the five. The frames of those four builds stand in `/mnt/nvme/scratch/luca/collection-engine/pin/`, beside the scenes built on `4cf07a5`. Built from the scene files as they stand, with the habitat of C5 in three instances, the 17 scenes are equal byte for byte on `4cf07a5` and `16578bc` (`pin/split` and `pin/16578bc`), so the measures hold on `16578bc` too. On `b31e20a` every scene draws as on `16578bc`. Drawn at 10 frames a second over the whole of each loop at 720 pixels square, no pixel of any scene differs between the two (`/mnt/nvme/scratch/luca/collection-engine/lab/join/engines.py`), so the measures hold on `b31e20a` too. The two engines draw a playlist apart only while a `dissolve` runs, where `b31e20a` keeps the stroke widths of the scene that fades in. `ecosystem-photo`, `sample-photo` and `labelled-sample-photo` park their brackets with the corners 10 units outside the frame, and their frames stand apart from the builds named above from 0.75 to 1.1 s only, while the brackets come in. `check` gives these scenes 21 `OutOfBounds` warnings on `b31e20a` and nothing else, the 21 of `4cf07a5`. One of them has no sentence in the paragraphs below. The `habitat-front` of `ecosystem-photo` warns from 2.20 s to 5.00 s for its parts `butterfly` and `dragonfly`, which leave the frame by its right side as the choreography asks, and a copy of the scene in which both stay gets no such warning. The pictures of the detail photographs, each a whole plant behind a `clip-path`, get no warning, since the check cuts a painted outline by its clips (`upstream/svgoat-out-of-bounds-counts-clipped-paint.md`, pull request 30 of `svgoat`). The door of the freezer gets none in `box-freeze` and `box-retrieve`, since the check widens a painted outline by what its stroke paints under the pose (`upstream/svgoat-out-of-bounds-stroke-reach-under-uneven-scale.md`, pull request 31 of `svgoat`). At `9fa35d6`, a probe in `/mnt/nvme/scratch/luca/svgoat-probe-engine` gives four `tween` steps in a row a curve each and gets one keyframe track with the four `cubic-bezier` segments, which is what the beats of the cuts need, and the joins are `Matched`, `Camera`, `Fade` and `Cut`, a matched or camera join compared pixel by pixel. Nothing is ever written in the `svgoat` repository from here, and a missing feature goes to its session as a requirement.

| Alternative | What it gives up |
| --- | --- |
| the Python rig `motion_proof.py` first, `svgoat` afterwards | the final form, every scene and join is written twice and the gaps of `svgoat` surface at the second writing |
| wait until the stack lands on `main` | the time, and requirements from the composite while the pull requests are open |

Joins. Luca chose the camera on a clip of the join from the cut to the wrap (`plans/animations/style/options/join-A-camera.mp4`, beside `join-B-fade.mp4`, `join-C-cut.mp4` and the poses in `joins-poses.pdf`). The camera closes in over 0.7 s on `GLIDE` and every stroke keeps its width. Seen 1.45 times closer, the end of the cut lands on the opening pose of the approved wrap storyboard, where 0.2 % of the pixels right of the plant differ by more than 40 of 255. The three camera joins add about 2 s to the playlist. Animated transitions between two views helped viewers follow objects from one to the other ([Heer and Robertson 2007](http://jheer.org/publications/2007-AnimatedTrans-InfoVis.pdf)), and a brief blank between two views of a scene makes even large changes hard to notice ([Rensink, O'Regan and Clark 1997](https://www2.psych.ubc.ca/~rensink/publications/download/PsychSci97-RR.pdf)).

| Alternative | What it gives up |
| --- | --- |
| a fade through paper at every change of framing, the seam of M9 | continuity, the filter disappears and returns at another size and place |
| a hard cut at every change of framing | a readable switch, the same filter grows 1.45 times and the plant vanishes between two frames |
| one framing from C6 to C13 | size, the filter stays at 0.62 and the folds and the code plate are drawn that small |

The plant at the edge. A camera that closes in 1.45 times keeps a piece of the plant in the frame, the mound up to 24 units in from the left edge and a stump of the stalk up to 6 units, 291 square units of ink. Luca chose a closer shot (D15), shown in `plans/animations/style/options/wrap-opening-candidates.pdf`. The filter then takes about 160 of the 240 units, and the wrap storyboard is redrawn at that size. A cut-in is "an instantaneous shift from a distant framing to a closer view of some portion of the same space" ([Bordwell and Thompson 2004, glossary](http://hcc.humanities.uci.edu/archive/Student/WritersHandbook/Bordwell-Thompson-film-terms.pdf)). A fade of the plant was never offered, since cross-fades are reserved for screens and a camera join is compared pixel by pixel.

| Alternative | What it gives up |
| --- | --- |
| the plant stays, cropped at the left edge of the wrap | a clean close shot, and C12 shown alone carries ink that nothing in it explains |
| the same size, the filter framed 24 units left of centre | a centred wrap |
| every cut carries the filter 16 units farther right | the approved end place of the cut, with seven proofs to rebuild and review |

The generators of the candidates are `joins.py` and `sliver.py` in `/mnt/nvme/scratch/luca/style-ref/joins/`.

The packet into the tube. Luca chose the move of the approved storyboard of C13 on a clip, `plans/animations/style/options/tube-move-A.mp4`. The camera pulls back 1.76 times from the packet of the wrap in 0.7 s on `GLIDE`, which brings the packet to 51 units and shows the mouth of the tube below it, the tube standing 58 units under its place and cut by the bottom edge of the frame. The packet then tips and drops into the tube, and the camera travels down those 58 units with it, so the scene ends with the whole tube in the frame. The pull back is the join out of C12. The scene of C13 opens on the pose it ends on, and its camera moves once, inside the scene.

| Alternative | What it gives up |
| --- | --- |
| the camera pulls back onto the packet alone and holds, the tube enters from below, and the packet lifts over the rim and slides in (`tube-move-B.mp4`) | the first pose of the approved storyboard, 0.9 s, and room, since the packet passes 1.5 units under the top edge on its way over the rim |

The generator of the two clips is `moves.py` in `/mnt/nvme/scratch/luca/collection-engine/tube/`.

The tube into the box. Luca chose the storyboard of C14 on stills, `plans/animations/style/options/box-storyboards-lying.png`. The box stands at 1.2 of its drawing, 168 units wide, and the tube at 0.48 of its size in C13, the longest that lies between the code plate of the box and its right wall. The tube waits upright above the open box while the code of the box is read, tips over as it drops, and rests lying on the pile of dry ice with its cap to the right, since Luca said "The falcon should likely be horizontal". The lid then comes down from the top right, the snowflakes start and the check pops. The box takes `accent`, which Luca chose, and the dry ice stays in ink. The box stands 17 units left of the middle, so the tube keeps the vertical line it holds in C13. The join out of C13 is a pull back of 2.1 times in 0.7 s on `GLIDE` onto the first pose, where the foot of the tube stands 20 units above the rim, so the close shot of C13 holds nothing of the box (D15). The scene of C14 is one held shot.

| Alternative | What it gives up |
| --- | --- |
| the tube upright, its foot behind the front pellets (`box-storyboards.png`, row A) | the lying tube Luca asked for, and a part of the packet behind the pellets |
| the tube upright in front of the pellets (`box-storyboards.png`, row B) | the lying tube Luca asked for, and the tube reads as standing before the pile |
| the box in ink (`box-storyboards-lying.png`, row A) | F14 for the box, and the scan line shows only beside the ink code plate |

The generators of the stills are `boards.py` and `lying.py` in `/mnt/nvme/scratch/luca/collection-engine/box/`.

The joins from C12 to C14 on the engine. The three approved scenes share no cast. `leaf-wrap` ends on the folded filter, `tube-scan` opens on the `packet` drawing and ends on the tube with its packet and its cap, and `box-preserve` opens on one `loaded-tube` drawing. A plain `camera` entry moves the camera between two scenes only where both hold the same instances of the same assets, and a playlist of the three with two `camera = 0.7` entries builds with two `StateMismatch` warnings and a fade at each join. The engine of D13 holds the join that the requirement `upstream/svgoat-camera-join-across-casts.md` asked for, pull request #32 of `svgoat`. A `camera` entry that also takes `from = { x, y, zoom }` and `fade-out = { instances, seconds, easing }` fades the named instances of the outgoing scene, switches in one frame to the incoming scene drawn through the stated framing and moves the camera over the incoming scene, and `check` compares both sides of the switch pixel by pixel. The playlists of the project enter `tube-scan` with `from = { x = 120.0, y = -32.668, zoom = 1.756863 }` and `box-preserve` with `from = { x = 120.0, y = 57.11, zoom = 2.083333 }`, each over 0.7 s on `GLIDE` after a `fade-out` of `check` over 0.2 s on `SWAY`, and `check` gives no warning at either join. The clip `plans/animations/collection/proof/wrap-to-box.mp4` plays the three scenes alone with these joins, drawn on `4cf07a5`.

The frames on both sides of each join meet, check aside. Seen 1.7569 times closer and centred on (120, −32.67) of its world, the first frame of `tube-scan` differs from the last frame of `leaf-wrap` on the packet by 360 of 518,400 pixels, counting a pixel whose channel is more than 40 of 255 apart. Seen 2.0833 times closer, which is 1 / 0.48, and centred on (120.00, 57.11), the first frame of `box-preserve` differs from the last frame of `tube-scan` by none. Seen 2.1 times closer it differs by 7,920, so the join takes 1 / 0.48, which the 2.1 of the table of scenes rounds. The cap of `tube-scan` waits where the close framing of the first join reaches 673 square units of it at the right edge, from 14 to 55 units down. The clip `tube-move-A.mp4` shows no cap there, since the tube of its rig has none. The frames are those of headless Chromium at 720 pixels square, and the generator of the measures is `measure.py` in `/mnt/nvme/scratch/luca/collection-engine/playlist/probe/`.

| Alternative | What it gives up |
| --- | --- |
| two bridge scenes entered by `cut = true`, each with the cast of the next scene, a fade of the check and a `camera` step | a comparison by the engine, which compares nothing at a cut, and two scenes that exist only for the playlist |
| the three scenes rewritten on one cast and one world | scenes that stand alone, which D6 shows one by one, and the pixels of three approved scenes |

The cap of `tube-scan` at the join. The cap waits up and to the right of the tube, where the scene alone never shows it and the close framing of the join out of C12 does. Visible there, it shows at the top right of the join until the camera has pulled back, and `check` warns `SeamDifference` 0.0108 (`/mnt/nvme/scratch/luca/collection-engine/reframe/`). Luca chose to hide it. One `fade` step shows the cap from 1.6 to 1.7 s, just before it swings in, and the engine holds its opacity at 0 until then. Against the scene Luca approved, 160 of the 174 frames of the loop are equal pixel for pixel, and in 14 frames, from 0.73 to 1.17 s while the packet drops, 1 to 7 pixels on the edge of the packet differ by 1 of 255 in one channel. Luca saw that measure and kept the hidden cap. The table of the replay against its rig under "Tube and scan" reads the same with it.

| Alternative | What it gives up |
| --- | --- |
| the cap parked farther right, at `translate_x = 160` | the approved flight of the cap into the frame |
| the cap left where the join shows it | the join of the approved clip, which shows no cap, and a build with no warning at a join |

The join from C11 to C12 on the engine. The approved join closes the camera in on the filter of the cut and then shows the wrap, so the camera moves over the outgoing scene, and the reframe join of the engine moves it over the incoming one. Declared as a reframe from the wide framing, `from = { x = 40.64, y = 58.52, zoom = 0.553571 }`, the plant vanishes in the frame of the switch and `check` warns `SeamDifference` 0.0242. A plain `camera = 0.7` entry warns `StateMismatch` and fades. The frames meet where the camera has arrived. Seen 1.806452 times closer, which is 1.12 / 0.62, and centred on (163.93, 154.03) of its world, the last frame of `leaf-cut-scalpel` without its check differs from the first frame of `leaf-wrap` by 690 of 518,400 pixels, counting a pixel whose channel is more than 40 of 255 apart. Eleven of them are the tip of the mound of the plant, which stays about 1 unit wide and 2 units tall inside the left edge of that framing and vanishes at the switch. The requirement `upstream/svgoat-camera-join-closing-on-outgoing-scene.md` asks for a playlist join that fades the check, moves the camera over the outgoing scene to a stated framing, switches and compares the two frames. Luca chose that route over the two below.

| Alternative | What it gives up |
| --- | --- |
| the move as steps of a second scene `leaf-cut-close`, a `fade` on the check and a `camera` step, with the wrap entered by `cut = true` (trial in `/mnt/nvme/scratch/luca/collection-engine/closein/`, clip `plans/animations/collection/proof/cut-to-wrap-trial.mp4`, 891 far pixels at the switch) | a comparison by the engine, which compares nothing at a cut, and a scene that exists only for the playlist, one per cut of a leaf |
| the same steps inside the approved cuts | the approved ending of each cut played alone, which D6 shows one by one |

Pull request #33 of `svgoat` holds that join. A `camera` entry takes `to = { x, y, zoom }`, the framing of the outgoing scene the camera moves onto before the switch. With `to = { x = 163.93, y = 154.032, zoom = 1.806452 }` and the `fade-out` of the check, the join from `leaf-cut-scalpel` to `leaf-wrap` builds with no warning, and both playlists of the project hold that entry. Drawn by headless Chromium at 720 pixels square on the branch of the pull request at `692792c`, its 42 frames from 4.4 to 5.8 s equal those of the second scene entered by a cut (`/mnt/nvme/scratch/luca/collection-engine/closein/`, playlist `close-in`, strip `plans/animations/collection/proof/cut-to-wrap-on-692792c.png`). On `16578bc` the frames on both sides of the switch differ by 893 pixels.

The join from C5 to C6. Luca asked for a camera that closes in on the plant while everything else of the ecosystem fades, bee included, so that the plant alone is left. The plant carries over from `site` to `plant`, which is the camera join of D14. Luca approved the look on the proof `plans/animations/style/options/join-site-to-plant.mp4`, with its poses in `join-site-to-plant-poses.png` (rig `/mnt/nvme/scratch/luca/style-ref/joins/site_to_plant.py`). The photograph and the check of C5 fade over 0.2 s on `SWAY`. The camera then closes in 1.9767 times, which is 0.85 / 0.43, over 0.7 s on `GLIDE`, and the grasses, the tree, the woodpecker, the boletes, the bee and the ground fade over the first 0.4 s of the move on `SWAY`. The butterfly and the dragonfly have left the frame by the end of C5. The plant of the habitat is a drawing of its own, with thicker stems, no veins and no mound, so the plant of C6 fades in over it during the first 0.4 s of the move and the small one fades out during the last 0.4 s. The clip ends on the pose C6 opens on, 840 of 518,400 pixels more than 40 of 255 apart, all on outlines, half a pixel of offset in the browser.

| Alternative | What it gives up |
| --- | --- |
| the bee flying out of the frame before the camera moves | the simple fade Luca asked for after seeing the bee fly tail first |
| a fade through paper, the join the table of scenes named first | the plant carried from one framing into the next |

The join from C5 to C6 on the engine. On the engine of D13 an entry with `to = { x = 124.729, y = 138.035, zoom = 1.976744 }` closes the camera in on the plant of the habitat and lands it where the plant of C6 stands, `fade-out` fades the photograph and the check ahead of the move, and `dissolve` states the fades of the approved clip inside the move, `fade-in` of C6 from 0 to 0.4 s, `fade-out` of `habitat-back` and `habitat-front` from 0 to 0.4 s and of `habitat-plant` from 0.3 to 0.7 s, all on `SWAY`. The join builds with no warning and 2 of 518,400 pixels differ across the switch (`/mnt/nvme/scratch/luca/collection-engine/dissolve/`, playlist `site-to-sample`). Luca approved it on `plans/animations/collection/proof/site-to-sample-on-b31e20a.mp4`, and with the label on `site-to-labelled-sample-on-b31e20a.mp4`. The engine cuts C6 at its own frame while it fades in and draws it at half its size with its stroke widths kept, so strokes paint twice as wide against the frame of C6 as in the scene alone. The brackets of C6 therefore wait with their corners 10 units outside the frame, their ink 6 units past its edges, and stay unseen during the move. The finding `upstream/svgoat-dissolve-shows-next-scene-outside-its-frame.md` holds the frames of `bdfb32c`, which showed them. Two things differ from the approved clip of the rig. The camera of the engine takes another path between the same two framings, with the drawing 12 of 720 pixels lower at 5.533 s, and meets the approved clip at both ends. `habitat-back` and `habitat-front` fade as two instances, so the ground shows through the foot of the tree at 5.333 and 5.467 s, where the rig faded them as one group. So that a fade can leave the plant, C5 draws the habitat as three instances stacked back to front, `habitat-back` with the grasses, the tree, the woodpecker and the boletes, `habitat-plant`, and `habitat-front` with the insects and the ground.

The joins from C6 to C11. The plant stands at one place on both sides of each, and nothing else of the approved scenes matches. C6 and C8 end on their photograph and its check, C8 opens with the name plate beside the plant and C11 with the filter waiting. Luca chose a handover that leaves the approved scenes as they are. The plant holds still, the photograph and its check fade out over 0.2 s on `SWAY`, with the name plate where the next scene has none, then the name plate or the filter fades in over 0.2 s on `SWAY`, and the scene plays. The proof `plans/animations/collection/proof/plant-handover.mp4`, with its poses in `plant-handover-poses.png`, plays C6 → C8, C6 → C11 and C8 → C11 and awaits his review (`/mnt/nvme/scratch/luca/collection-engine/before-cut/handover.py`). Its frames are those of the scenes on `4cf07a5`, and the fade in alone is composed from the frame before and the frame after the switch.

| Alternative | What it gives up |
| --- | --- |
| each scene opens on the plant alone and brings its own thing in as its first beat | the approved openings of C8 and C11 |
| the thing appears in the frame of the switch (strip `plans/animations/collection/proof/joins-before-cut-probe.png`) | a join with no jump, and a build with no warning, `SeamDifference` 0.0048 into C8 and 0.0576 into C11 |
| a fade through paper | the plant standing still across the join, which D14 asks for |

The handover on the engine. On `16578bc` an entry with `camera = 0.3` and `to = { x = 120.0, y = 120.0, zoom = 1.0 }`, a move with no travel, carries it. `fade-out` fades what leaves over 0.2 s ahead of the move, and `dissolve` fades the next scene in from 0 to 0.2 s and the `plant` of the outgoing scene out from 0.2 to 0.3 s, under the plant of the next scene. The three joins build with no warning and no pixel changes by more than 40 of 255 across the switch (`/mnt/nvme/scratch/luca/collection-engine/dissolve/`, playlists `sample-to-label-settled`, `sample-to-cut-settled` and `label-to-cut-settled`, clip `plans/animations/collection/proof/plant-handover-on-bdfb32c.mp4`, drawn on the head of pull request #34). Of their 90 frames at 720 px, 86 are within 2 pixels of the frames of the proof, and the 4 around the end of the fade in differ by up to 1,107 pixels along the edges of the plant, which is drawn twice there. From the end of the fade in to the switch, at 240 px, no pixel changes by more than 17 of 255 from one frame to the next. With `camera = 0.2` and the plant of the outgoing scene held to the switch, the engine warns `StillOnScreen` on `plant` and 1,095 pixels of its edges change in the frame of the switch. Nothing more is asked of the engine for the handover. A playlist entry declares no fade, and where two scenes share nothing the engine warns `StateMismatch` and inserts a cross-fade of 0.5 s with both scenes on screen at its middle. The requirement `upstream/svgoat-playlist-declared-fade-through-background.md` asks for a declared fade of stated seconds that fades the outgoing scene out before the incoming one fades in.

The playlists of the project. `plans/animations/collection/playlists.toml` holds two for the collection, since a playlist of the engine is one fixed list and C8 plays only with a label. `site-to-box` plays `ecosystem-photo`, `sample-photo`, `detail-photo-flower`, `detail-photo-herbivory`, `blade-clean`, `leaf-cut-scalpel`, `leaf-wrap`, `tube-scan`, `box-preserve` and `box-freeze` and lasts 57.25 s. `site-to-box-labelled` plays `ecosystem-photo`, `labelled-sample-photo`, `label-photo`, the two detail photos and the same six scenes after them and lasts 62.55 s. C10 has no scene and stands in neither. Luca asked for the detail photos of the flower and of herbivory and for the freezer in the playlists. The detail photos are C7, a step of the advanced template. They follow C6, and on Luca's word they follow C8 where the plant bears a label, since the detail scenes hold no name plate and the plate then leaves the frame once. Freeze closes each playlist. Luca asked that the cleaning of the cutter be shown before the knife is used, so `blade-clean` stands right before the cut. Nothing of the `plant` framing carries into the held shot of the scalpel, and the cut opens with no scalpel in the frame, so both joins of the cleaning are the fade through paper of D14, 0.2 s out and 0.2 s in as the seam of M9. The engine of D13 plays it from an entry with `camera = 0.2` and `to = { x = 120.0, y = 120.0, zoom = 1.0 }`, a `fade-out` of every instance of the outgoing scene over 0.2 s and a `dissolve` whose `fade-in` runs from 0 to 0.2 s, both `linear`, and the frame where the fade turns is blank paper. The handover with the plant held joins the scenes of the `plant` framing that follow each other, C6 or C8 into the flower and the flower into herbivory. Each is the entry of "The handover on the engine", with `camera = 0.3`, a `fade-out` over 0.2 s of what leaves, and a `dissolve` that fades the next scene in from 0 to 0.2 s and the `plant` of the outgoing scene out from 0.2 to 0.3 s. What leaves is the photograph, the check, the brackets and the glint, and with them the name plate of `label-photo` and the `feature` of a detail photo. `labelled-sample-photo` and `label-photo` hold the plant and the name plate at the same places, so nothing fades in between them. That join fades the photograph and the check out over 0.2 s on `SWAY` and enters `label-photo` with `camera = 0.1` and `from = { x = 120.0, y = 120.0, zoom = 1.0 }`, a switch the engine compares pixel by pixel. C14 meets Freeze on the box. `box-freeze` opens on the box C14 ends on at 0.4167 of its size, so its entry carries `camera = 0.7` on `GLIDE` and `to = { x = -80.053, y = 265.592, zoom = 0.4167 }`, a pull-back that lands the box of C14 on the box of Freeze. The check and the snowflakes of C14 fade out over 0.2 s ahead of the move, and the `dissolve` fades Freeze in from 0.19 to 0.2 s and the box, the tube, the plate and the lid of C14 out from 0.2 to 0.4 s. The box of Freeze is shrunk with its strokes and the engine keeps the stroke widths of the scene that fades in, so the two boxes differ in the weight of their lines through the whole move, and the tube in the box shows a pale double for as long as Freeze fades in. Luca chose the fade of 0.01 s on `plans/animations/collection/proof/into-box-freeze-form-3.mp4` and the sheet `into-box-freeze-forms.png`, beside fades of 0.2, 0.1 and 0.05 s, which hold the double in 5, 3 and 2 frames at 60 frames a second. A fade of 0.01 s is shorter than a frame at that rate, and the engine takes no fade of zero length. No frame of the join holds the double, and the lines of the box turn from heavy to thin and the wall of the freezer appears at the left edge in one frame (`/mnt/nvme/scratch/luca/collection-engine/lab/join/retime.py` and `pale_built.py`). `check` gives the project 27 `OutOfBounds` warnings and nothing else, the 21 of the scenes of the collection and 6 of the scenes of the lab procedure. Across the switches, drawn by headless Chromium at 720 pixels square, 2, 0, 0, 0, 0, 893, 367, 3 and 16 of 518,400 pixels differ in `site-to-box`, and 2, 29, 0, 0, 0, 0, 893, 367, 3 and 16 in `site-to-box-labelled` (`/mnt/nvme/scratch/luca/collection-engine/dissolve/pin_clips.py`). Luca approved both playlists on the clips `plans/animations/collection/proof/site-to-box-on-b31e20a.mp4` and `site-to-box-labelled-on-b31e20a.mp4`, and with them what no earlier proof showed, the two playlists in place of the one of the table of scenes, the join from `labelled-sample-photo` to `label-photo`, the handovers around the detail photos, the fades through paper around the cleaning and the pull-back from C14 to the freezer. The file also holds `freezer-to-balance`, the playlist of the lab procedure that `plans/lab-animations.md` describes.

The box into the freezer. Luca made three choices on stills before the scene was animated. The freezer is an upright one seen from the front (`plans/animations/style/options/freezer-forms.png`), it is ink and its display reads its temperature (`freezer-tones.png`), and the box is the box C14 ends on, the tube lying on the dry ice under the lid, shrunk with its strokes (`freezer-box.png`). The box waits on the right of the freezer while the code of the freezer is read, slides onto the upper shelf, and the door swings shut over it, so the last pose shows the shut freezer and no box. The snowflakes then start on the right of the freezer and the check pops. The reading of the display comes from `temperature_k` of the freezing step, and the proof draws its default as `−70°`. The scene is one held shot.

| Alternative | What it gives up |
| --- | --- |
| a chest freezer cut open like the box (`freezer-forms.png`, B) | the usual shape of a −70 °C laboratory freezer, and it reads as a larger box with a display |
| the freezer in `second` (`freezer-tones.png`, A and C) | the ink that F14 gives an instrument, and the ink brackets of the scanner would stand on colour |
| a blank display (`freezer-tones.png`, C and D) | the temperature, so nothing tells this freezer from one at −20 °C |
| the dry ice alone in the box, every stroke at its width (`freezer-box.png`, B) | the tube that C14 put in |

The generator of the three stills is `forms.py` in `/mnt/nvme/scratch/luca/collection-engine/freezer/`.

The box out of the freezer. Retrieve plays Freeze backwards with the freezer, the door and the box of Freeze. The freezer stands shut while its code is read, the door swings open through the pose that shows it edge on, and the box slides off the upper shelf to the place where it waits at the start of Freeze. Luca chose the ending on a still, `plans/animations/style/options/retrieve-endings.png`. The door stays open and no snowflake falls, so the last pose is the first pose of Freeze with a check. The check stands under the box at (196, 138), since the box rests where the check of Freeze stands. The scene is one held shot.

| Alternative | What it gives up |
| --- | --- |
| the door swings shut again behind the box (`retrieve-endings.png`, B and D) | the exact reverse of Freeze, and 0.7 s |
| three snowflakes around the box once it is out (`retrieve-endings.png`, C and D) | the snowflakes as the sign that a step cools, which they are in C14 and in Freeze |

The generator of the still is `ends.py` in `/mnt/nvme/scratch/luca/collection-engine/retrieve/`.

The blade cleaned before the cut. Clean the blade holds one shot, the scalpel of the cut lying across the frame at 1.7 of its drawing with its blade to the left. A sheet of paper is wetted from a wash bottle, comes down onto the back of the blade, folds in two over it, wipes it twice from the handle to the tip and is thrown out of the frame. Three sparkles then twinkle around the blade before the check. Luca chose the bottle and the tones on stills, `plans/animations/style/options/clean-forms.png` and `clean-tones.png`, asked on the clips for the sparkles and for the paper to be shown folding, and approved the scene on its clip. One sheet plays the whole scene, and it folds as a panel of the filter folds in C12.

| Alternative | What it gives up |
| --- | --- |
| a spray bottle that wets the blade (`clean-forms.png`, B) | the ethanol on the paper, which is what wipes |
| the paper in `accent` and the bottle in `second` (`clean-tones.png`, B) | `accent` and `second` as the colours of the filter and of the tube |
| one glint on the clean blade | a sign of its own for a clean blade, since one glint is the flash of a photograph |
| a second drawing of a folded paper that takes the place of the sheet | the fold, and one paper from the bottle to the bin |

The generator of the two stills is `forms.py` in `/mnt/nvme/scratch/luca/collection-engine/clean/`.

Open points, none of which the first composite needs before its storyboards.

1. What the cut scene shows when a template names no tool, as the built basic template does.
2. How a box that holds liquid nitrogen is drawn, and what part the dewar plays beside it.
3. The storyboard of C10. C5 takes the four key poses of C6 around the habitat.
4. Which colours `note` and the dark `sample`, `accent` and `berry` take where the colour-blind check of the engine refuses the palette. The measures stand under "Colour-blind check" below, with the colours of the tube and of the light `berry`, which are settled.
5. The joins into and out of C10 Pairing photo, which has no scene yet. They follow the handover of the other scenes of the `plant` framing, and what C10 ends on and what it needs from C8 are open until its storyboard exists.
6. Where Retrieve stands in a playlist. Freeze closes both playlists of the project on Luca's word, and the pull-back that joins it to C14, under "The playlists of the project", awaits his review.
7. What Clean the blade shows when the tool is a pair of scissors or a gouge, and which procedure carries its data, since `asset-procedure-schema` holds none for cleaning a tool. It stands right before the cut, on Luca's word.

Order of work, each step on Luca's word.

1. Build the photograph choreography on C6 and then C5 with the `habitat` drawing, both of which Luca approved, then C8 with a `label-stake` drawing, and C10.
2. Animate the leaf cut with a scalpel. The scene `leaf-cut-scalpel` plays the cut Luca approved.
3. Animate C12 at the size of D15. The scene `leaf-wrap` plays the wrap Luca approved, the scene `tube-scan` plays the C13 he approved, the scene `box-preserve` plays the C14 he approved, the scene `box-freeze` plays the Freeze he approved, the scene `box-retrieve` plays the Retrieve he approved, and the scene `blade-clean` plays the blade cleaning he approved.
4. Assemble the playlist with its joins. The project plays scenes 4, 5, 6 for the flower, 6 for herbivory, 16, 9, 10, 11, 12 and 14 as the playlist `site-to-box`, and the same with scene 7 between C6 and the detail photos of a labelled plant as `site-to-box-labelled`. Scene 8 waits for open point 5.
5. Swap the stand-in of the leaf in the two leaf cuts for `release` and `contain`, which the engine of D13 holds.

Every step exports the drawings it needs from `style_sheet.py` as `svgoat` assets. The first scene on the engine is the approved leaf cut with scissors, compared frame by frame with `cut-motion.svg`.

Engine project. `plans/animations/collection/` holds `project.toml`, `theme.toml`, `assets/` and `scenes/`, which `svgoat build project.toml OUT` compiles. `export_assets.py` writes the theme and the drawings `plant`, `filter`, `scissors`, `scalpel`, `check`, `bracket`, `glint` and `card` from `style_sheet.py`. An asset takes no style sheet, so every class becomes attributes with `role:` paints. A drawing is painted in `ink`, and a scene binds `sample` or `accent` to an instance or to a part. `replay.py` turns a track of `motion_proof.py` into `tween` steps and writes a scene as TOML. With it `replay_leaf_cut.py` writes the scenes of the leaf cut, with scissors and with a scalpel, and `replay_sample_photo.py` the scene of the sample photo, so no pose and no beat is typed twice.

Colour-blind check. A theme refuses two roles that lie closer than `min_delta_e` (CIEDE2000) under typical vision or under simulated protanopia, deuteranopia or tritanopia. The example project of the engine sets 10. The table lists the pairs of the palette that lie under 10 in a scheme, each with the vision that brings the pair closest, measured with `svgoat check` on a theme of the two roles beside `ink` and `paper`.

| Roles | Light scheme | Dark scheme |
| --- | --- | --- |
| `sample` and `berry` | 14.0, deuteranopia | 9.3, deuteranopia |
| `berry` and `note` | 19.6, protanopia | 4.4, protanopia |
| `sample` and `accent` | 8.3, tritanopia | 7.8, tritanopia |
| `berry` and `bark` | 14.2, tritanopia | 9.2, tritanopia |

`theme.toml` holds the light colours of the seven roles the scenes paint (`ink`, `paper`, `sample`, `accent`, `second`, `bloom`, `berry`) with `min_delta_e = 8.0`. A built scene paints with `var(--svgoat-sample, #009966)` and its like, so the dark scheme arrives through the custom properties of the app and no check of the engine sees it. The dark colours fail at 8.0, since `sample` and `accent` lie 7.8 apart there.

The berry. The fruit cut shows the berries on their green stalk, `berry` beside `sample`. The light `--color-berry` is `oklch(45% 0.21 2)` (`#A6004C`), which Luca chose on 2026-12-09 on the sheet `plans/animations/collection/proof/berry-colours.png`, which shows each choice as drawn and as a deuteranope sees it. At the hue and the chroma of the token, 45 % of lightness lies farthest from the roles of the theme, 13.0 from `ink` under protanopia and 14.0 from `sample` under deuteranopia. At 60 % it lies 2.6 from `sample` under deuteranopia, and a theme that holds both is refused. A redder berry stands near `--color-situation-aborted` and `--color-role-consumed` of the app. The proofs of the rig in `plans/animations/style` paint the berries `#DC3176`, the colour they were written in, and stay so on Luca's word.

The tube. C13 shows the tube beside the packet, `second` beside `accent`. `second` reads a token of its own, `--color-second`, `oklch(50% 0.22 293)` in the light scheme (`#6E37D2`) and `oklch(60% 0.22 293)` in the dark one (`#8A5AF4`), which `style_sheet.py` holds in `PENDING_TOKENS`. The check measures it 10.3 from `accent` in the light scheme and 15.9 in the dark one, both under deuteranopia, and no other role of the palette lies closer to it. Luca chose it on a still of the four tones under typical vision and under simulated deuteranopia, `plans/animations/style/options/tube-tones.png`.

| Alternative | What it gives up |
| --- | --- |
| `--color-role-intermediate` for the tube with `min_delta_e` at 4.0 | the guard for every pair of roles, and the token lies 4.3 from `accent` under deuteranopia, two blues told apart by shape alone |
| the tube in ink | F14, the tube reads as a tool beside the packet it holds |
| the tube in `bloom` | yellow as the colour of the flower head |

Replay of the leaf cut. The scene `leaf-cut-scissors` plays the approved cut on the engine at `4cf07a5`. Both loops were captured in Chrome at 30 frames per second and 720 by 720 pixels, and a pixel counts as apart when a channel differs by more than 40 of 255. The loop of the engine opens with its fade in, so its frames are read 0.2 s later.

| Span of the loop | Frames | Frames with a pixel apart | Worst frame |
| --- | --- | --- | --- |
| before the cut, 0 to 2.24 s | 68 | 0 | 0 pixels |
| after the cut, 2.24 to 4.6 s | 70 | 7 | 14 of 518,400 pixels |
| seam, 4.6 to 5 s | 12 | 4 | 1,124 pixels, 0.22 % |

At the seam the engine fades at an even pace over a still last frame. The rig fades on `SWAY` while the stem ends its rest sway, which stands 0.25° short of upright at 4.6 s. M9 names no curve for the fade, so the engine was asked for none (gap 25).

The scene holds two stand-ins.

| Stand-in | In place of | Gap |
| --- | --- | --- |
| the plant starts with its leaf released, one `plant/leaf` instance rides the plant until the cut and one lies `inside` the filter from the cut on | a `release` step at the cut | 23 |
| the check starts at a thousandth of its size and a `tween` multiplies it by 1180 | a check that grows from nothing | 24 |

The scene `leaf-cut-scissors-release` uses the `release` step. From the cut on it draws the freed leaf in front of the front layer of the filter, and 4,272 pixels a frame lie apart on average (0.82 %).

The scene `leaf-cut-scalpel` plays the approved cut of a leaf with a scalpel, with the same two stand-ins, and is compared with `leaf-scalpel-cut-motion.svg` in the same way.

| Span of the loop | Frames | Frames with a pixel apart | Worst frame |
| --- | --- | --- | --- |
| before the cut, 0 to 2.24 s | 68 | 1 | 1 pixel |
| after the cut, 2.24 to 4.6 s | 70 | 8 | 14 of 518,400 pixels |
| seam, 4.6 to 5 s | 12 | 4 | 1,123 pixels, 0.22 % |

The count depends on where the scalpel rests out of the frame. With it resting at `(194.64, 3.25)` and every other pose unchanged, 87 to 104 pixels lay apart at three instants of the approach, none by more than 57 of 255.

Trial of `contain`. Pull request #27 of `svgoat` at `044c374` adds a `contain` step, and with it the scene needs no stand-in for the leaf. `/mnt/nvme/scratch/luca/collection-engine/prs/contain_scenes.py` writes both leaf cuts with a `release` of the leaf and a `contain` of it in the filter at the cut, then the fall as tweens in the units of the filter. The two steps build to the same bytes in either order. Compared with the approved proofs in the same way, the scenes give the counts of the two tables above. Against the frames of the scenes with the stand-in, no channel of a pixel differs by more than 1 of 255, in at most 61 pixels of a frame, and at seven instants within 2 ms of the cut the frames match as closely, so the swap shows no frame without the leaf. The exit state holds the instances of the stand-in at the same poses, `leaf` inside `filter`. Each built scene carries the free leaf that `release` makes and `contain` replaces at the same instant, as a hidden group with five keyframes of opacity 0. It takes 1,250 of the 24,486 bytes of the scene with scissors and 1,246 of the 20,440 bytes of the scene with a scalpel, and `check` notes it as `leaf: never visible`. The engine of D13, `4cf07a5`, holds `contain`, and the project still plays the stand-in. The swap waits for Luca's word. `trial.sh` beside that script runs every measure of the trial.

`plans/animations/collection/proof/` holds the clip `leaf-cut-replay-comparison.mp4` (approved, replay and their difference) and the sheet of seven instants `leaf-cut-replay.pdf`. For the scalpel it holds the clip of the scene `leaf-cut-scalpel.mp4`, the comparison `leaf-cut-scalpel-replay-comparison.mp4` and the sheet of the three rooms `leaf-cut-scalpel-rooms.pdf`. Their generators are `compare.py`, `figure.py` and `scalpel_sheet.py` in `/mnt/nvme/scratch/luca/collection-engine/`, where `scalpel_room.py`, `scalpel_measures.py` and `scalpel_cover.py` take the measures of the scalpel.

Sample photo. The scene `sample-photo` plays C6 on the engine at `4cf07a5`. Luca approved its four key poses on `plans/animations/style/options/sample-photo-storyboard.pdf` and its motion on the clip of the scene, `plans/animations/collection/proof/sample-photo.mp4`. The plant stands where the cut of a leaf opens on it, in ink with its leaf in `sample`. Four brackets come in from outside the corners of the frame and close on the whole plant. They open 2 units wider, shut 2 units past their place and settle, and a glint pops inside their top right corner as they shut. A photograph grows from nothing where the glint was, falls along an arc to its place beside the plant, dips and settles. The brackets leave upwards and downwards, and a check pops above the photograph. `plans/animation-style.md` holds the rules of the photograph and the beats.

Luca chose three things on the sheet.

| Choice | Passed over |
| --- | --- |
| the flash is a glint, the exposure burst of the Photographing icon | a blink that sends the picture to paper for a tenth of a second, as `snap` plays it over its subject. Ink and paper swapped inside the brackets. Brackets whose arms run along the sides until the frame closes |
| the photograph shows the plant as the viewfinder holds it, shrunk with its strokes | a small plant drawn for that size by the rules, one more drawing for every subject. A picture that names no subject, a hill under a sun |
| the photograph stays under the check until the scene fades | a photograph that rests for a moment and leaves through the top right corner |

Measures of the poses, in frame units.

| Thing | Measure |
| --- | --- |
| viewfinder | centre lines from `(7, 16.75)` to `(141.4, 164.5)`, arms of 18 units. Its ink lies 3.0 units from the left edge, 12.75 from the top edge and 5.55 from the plant |
| glint | radius 13, centred 23 units inside the top right corner of the viewfinder, 7.27 units from the brackets and 25.27 from the plant |
| photograph | a card of 61.2 by 64.5 units along the centre line of its stroke, at rest about `(192.7, 160.25)`, 12.75 units from the brackets, 5.25 from the check and 12.5 from the right edge |
| picture | the drawing of the plant at 0.3 of its size, which is 0.353 of the plant that stands in the scene. Its stalk is 1.05 units thick at the least, its midrib and its paper outlines 0.88 |
| ink | 8.0 %, 8.7 %, 12.6 % and 11.4 % of the frame at the four key poses. The scene opens on the plant alone, at 6.0 %, under the band of 8 to 20 % that the style sets |

Two routes are set so that nothing crosses. `flight.py` in `/mnt/nvme/scratch/luca/collection-engine/photo/` measures them on rasters of the rig, 60 a second. Luca approved both on the clip and has seen neither of the other ways.

| Route | Clearance | The other way |
| --- | --- | --- |
| the photograph comes out where the glint was, 74.3 units left of its place and 120.5 above it | 20.0 units from the plant and 9.8 from the brackets at the least | out of the middle of the viewfinder it lies over the plant for 0.13 s, with up to 214 square units of the plant under its paper, and grazes a bracket |
| the brackets leave straight up and down, every one by the 98.5 units that take the ink of the lower ones 1 unit past the bottom edge | 12.75 units from the photograph at the least | on the way back to the corners of the frame the lower right one passes behind the photograph for 0.15 s, up to 307 square units of it hidden |

At the shot the brackets stand 2.8 units from the plant, and the glint at its largest 3.5 units from the brackets. The check at its largest comes 2.5 units from the photograph.

The scene holds nine instances and 36 `tween` steps, written by `replay_sample_photo.py` from the tracks of the rig. The brackets are one drawing turned by quarters. The picture is the `plant` asset a second time, `inside` the card and shrunk by its `pose`, so it follows the card. The glint, the photograph and the check start at a thousandth of their size, the stand-in of gap 24. `snap` is left out. At `9fa35d6` it draws a closed frame in a stroke of 2 units along the view box of its subject, flashes a paper rectangle over that box at 95 % and sends a card of 24 by 18 units with a chevron to a corner of the scene (row 26 of the gap list).

| Property of the engine | What follows |
| --- | --- |
| `tween` steps that overlap on one instance add up, and their sum is written as linear pieces about 1/30 s long (row 27) | the fall of the photograph, eased sideways on `GLIDE` and downwards on `GRAVITY`, plays in 14 pieces and lies up to 0.95 units from the rig |
| a `pose` scales an instance with its strokes about the pivot of its asset, which is the middle of the view box where the asset names none | `replay_sample_photo.py` reads that middle from the exported `plant` to place the picture |
| an instance that is not whole inside the view box warns (row 21) | the four brackets warn `OutOfBounds`, as the tools of the leaf cuts do |

The scene is compared with `sample-photo-motion.svg` in the same way as the leaf cuts, over its loop of 5.4 s.

| Span of the loop | Frames | Frames with a pixel apart | Worst frame |
| --- | --- | --- | --- |
| brackets come in, 0 to 1.72 s | 52 | 35 | 0.08 % of the pixels |
| shot, 1.72 to 2.4 s | 20 | 20 | 0.09 % |
| photograph, 2.4 to 3.35 s | 29 | 29 | 0.92 %, at 2.73 s |
| brackets leave, 3.35 to 4.05 s | 21 | 21 | 0.22 % |
| check and rest, 4.05 to 5 s | 28 | 28 | 0.14 % |
| seam, 5 to 5.4 s | 12 | 3 | 0.14 % |

Two causes account for the counts. While the photograph falls, the linear pieces of the engine put it up to 0.95 units from the rig. At the rests Chrome softens different edges in each drawing. With the brackets standing, 227 pixels of a frame lie apart, 206 of them on the bottom left bracket, which the engine turns by 270°, and none by more than 60 of 255. Once the brackets are gone, 704 pixels lie apart, 615 of them along the top side of the card, whose edges fall on pixel boundaries and come out soft in the rig, where the photograph sits in three nested animated groups. None differs by more than 71 of 255, and a cut through each side of the card sums to between 24.00 and 24.02 pixels of ink in both, the 8 units of its stroke.

`plans/animations/collection/proof/` holds the clip of the scene `sample-photo.mp4`, the comparison `sample-photo-replay-comparison.mp4` and the sheet of ten instants `sample-photo-replay.pdf`.

Ecosystem photo. The scene `ecosystem-photo` plays C5 on the engine at `4cf07a5`, the choreography of the sample photo around a habitat that never holds still and in which a dragonfly takes a butterfly, since predation belongs to an ecosystem. Luca approved the first habitat on `plans/animations/style/options/habitat-combined.pdf` and the scene as it stands on its clip, `plans/animations/collection/proof/ecosystem-photo.mp4`. The habitat is a meadow under a tree. The plant to collect stands under the bough with low weeds on its right, two boletes grow between it and the trunk, one with its cap spread and close beside it a smaller, chunky one with its cap still closed, drawn after a young *Boletus edulis* and leaning 25° to the right, a woodpecker with a long beak clings to the left side of the trunk, a bee flies over the flower and a butterfly beside it, and a dragonfly flies over the woodpecker, all on one mound. On Luca's word the insects are drawn at 0.5 of the size he approved them at, shrunk with their strokes, and the woodpecker at 1.25 of its drawing. Every blade and every ear is sunk 1.5 units into the mound at the lower side of its foot, and the stem of each bolete is sunk as well, so nothing floats over the arc of the ground. The habitat is drawn in frame units for the box the viewfinder of the sample photo closes on, from `(13, 24.75)` to `(135.4, 156.5)`, so the brackets, the glint, the photograph and the check keep their places and their tracks. The photograph holds the habitat as it stands at the shot, 1.72 s, the dragonfly 3.0 units short of the butterfly, shrunk with its strokes, and its picture stays still while the habitat goes on moving.

Luca chose three things on two sheets, `habitat-candidates.pdf` and `habitat-combined.pdf` in `plans/animations/style/options/`.

| Choice | Passed over |
| --- | --- |
| the meadow joined to the tree, with a butterfly, a bee and a dragonfly | each of the three candidates alone, the plant under a tree with a tuft of grass, the plant among grasses in seed with a butterfly, and two hills under a sun with a far tree |
| the butterfly has an egg-shaped body inside a rim of paper 1 unit wide and clubbed antennae, the bee has antennae and a stinger, and every antenna is 1.2 units thick | antennae 2.5 units thick, the smallest feature of the style, and a rim of 2.5 units, the paper outline of F7, both of which Luca found too heavy |
| the colour of the leaf to collect is left to each scene, and this scene gives it `sample` | a plant all in ink, and a shrub in its place |

Measures of the poses, in frame units.

| Thing | Measure |
| --- | --- |
| habitat | at rest paints from `(15.75, 25.25)` to `(132.5, 156.5)`, 4.25 units from the brackets at rest. The photograph keeps 24.75 units from everything that stands on the mound |
| plant of the habitat | the plant drawn for 0.43 of its size by the rules, its stems 2.5 units thick at the least, its leaves 6.9 units wide and without a midrib, the eye of its flower 3.6 units across |
| insects | at 0.5 of their drawings the bee paints 15.25 by 10.5 units, the butterfly 11.75 by 12.5 and the dragonfly 12.25 by 15.0. Their antennae are 0.6 units thick, the rim of paper about the body of the butterfly 0.5 and the stripes of the bee 1.25. At rest the bee keeps 12.23 units from the plant and 18.68 from the butterfly, the butterfly 13.22 from the plant, and the dragonfly 7.0 from the tree, 30.68 from the grasses and 5.0 from the woodpecker |
| woodpecker | seen from the side at 1.25 of its drawing, 27.25 units tall, reaching 20 units out from the bark of the left side of the trunk, between 81.25 and 108.5 units down the frame. It leans back on a tail whose tip rests on the bark at `(46, 108)`, one foot grips the bark, and the tip of its beak stops 2.5 units short of it. Its beak reaches 7.25 units out of its head, where it is 4.9 units deep, and ends in a point. Its foot is 2.25 units thick, the tip of its tail 1.75 and its round eye of paper 1.8 across. It keeps 4.61 units from the grasses at the least |
| boletes | the spread one has a cap 11.5 units wide and stands 11.5 high. The young one stands 7.4 high along its stem, which bulges to 5.5 units under a closed cap 6 wide, and leans 25° to the right. The spread one keeps 3.29 units from the trunk. A line of paper 1.25 units wide parts the two, on Luca's word to bring them closer than the smallest feature. The young one keeps 4.75 units from the stem of the plant, and its cap 2.75 from the mound |
| weeds | four blades, the tallest about 10 units over the mound, 4.25 units from the stem of the plant and under the stalk of the leaf to collect |
| glint | at its largest 13.66 units from the crown of the tree and 15.32 from the dragonfly, which passes under it with the butterfly |
| picture | the habitat at 0.353 of its size. Its antennae are 0.21 units thick, the rim of the butterfly 0.18, the stripes of the bee 0.44 and the eye of the woodpecker 0.63 across |
| ink | 13.9 %, 14.5 %, 19.0 % and 17.7 % of the frame at the four key poses, inside the band of 8 to 20 % that the style sets |

The sheet Luca approved shows the plant at 0.45 of its size, the mound out to the sides of the box, the insects twice as large, the bee about `(119, 79)`, the dragonfly about `(27.5, 81)` and the weeds between the tree and the plant. The scene draws the plant at 0.43, the ends of the mound 3 units inside the box, the insects at 0.5 of that size, the bee about `(116, 81)`, the dragonfly at `(27, 66)`, over the woodpecker, and 16° nearer to upright, and the weeds on the right of the plant, where Luca asked for them. With the measures of the sheet the brackets, which shut 2 units past their place at the shot, meet the ends of the mound and come 1.25 units from the tip of the leaf. In the scene the brackets keep 2.25 units from the habitat at the shot and the photograph 24.46 units from the bee at the least. `loop_flight.py` in `/mnt/nvme/scratch/luca/collection-engine/habitat/` measures the scene on rasters of the rig, 30 a second, and `stand.py` beside it measures what stands on the mound at rest.

Nothing stops for the photograph. Each insect flies in the way of its kind, its wings beat for as long as it is in the frame, the woodpecker pecks the trunk in bursts, and the dragonfly takes the butterfly an instant after the shot.

| Part | Motion |
| --- | --- |
| wind | gusts lean the plant 1.2°, -0.5°, 0.8°, -0.6°, 1.0° and -0.5° at 0.6, 1.3, 2.0, 2.7, 3.4 and 4.2 s, and it stands upright again at the fade, 5 s. The bough and the crown of the tree lean 0.9 times as far about the foot of the bough. The tall blades lean twice as far 0.1 s late, the ears 1.6 times as far 0.2 s late and the weeds 2.5 times as far 0.15 s late, each about the foot of its tuft |
| bee | a wave that ends on the flower. Its course swings it 2.2 units right and 11.1 down by 0.8 s, then 9.5 units left onto the flower by 1.15 s, 7.29 units left of its place and 14.23 below it, where its head lies on the upper right petal. It feeds there until 3.0 s, through the shot and the fall of the photograph, and then climbs back in an arc on the right to end on its place at the fade. A bob on the course lifts and drops it 3.5 units and turns it 6° each way, 16 times in the scene, and keeps 0.2 of both while the bee feeds. Its wings turn 22° each way about their root, 40 times in the scene |
| butterfly | a wave as well, slower. Its course swings it 17 units to the right, out of the box while the viewfinder is open, and 37 units up to `(124, 71)` by 1.15 s. It sinks 2.5 units and tips 6° as its wings rise, once every 0.42 s, and its wings fold onto the line of its body to 0.35 of their span with each flap. From 1.76 s it rides at the head of the dragonfly, still flapping |
| dragonfly | one straight lane from its place to the butterfly, 3.0° below level. It drifts 4 units along its heading from 0.2 to 0.5 s, turns 87.0° onto the lane from 0.8 to 1.1 s while it backs 1.5 units, gathers speed over 33.8 units from 1.26 to 1.52 s and then flies 260 units a second. It passes over the woodpecker and then, from 1.47 to 1.70 s, behind the trunk, the bough and the lowest lobe of the crown, is 3.0 units short of the butterfly at the shot, reaches it at 1.76 s with its head on the body of the butterfly, and carries it through the open right side of the viewfinder and out of the frame by 2.31 s. Its two pairs of wings fold to 0.6 of their span and open again every 0.2 s, the hind pair half a beat behind the fore pair. Both insects stay away until the scene has faded |
| woodpecker | pecks. It rocks about the tip of its tail in three bursts that start at 0.35, 2.05 and 3.75 s, four pecks to a burst, one every 0.2 s. A peck turns it 6.5° towards the trunk in 0.07 s, which lands the tip of its beak on the bark, and takes it back in 0.13 s. Its eye shuts with every strike, down to 0.08 of its height as the beak lands, and is open again when the bird is back. Between the bursts it rests with its eye open, as it does at the shot |

Ink on ink hides the dragonfly behind the tree, so the pass needs no part of its own, and it joins the head of the bee to the petal from 1.13 to 3.13 s and the tail and the foot of the woodpecker to the trunk. Apart from the pass, the catch, the feeding and that hold, the bee keeps 9.09 units from the butterfly at the least, 11.75 from the dragonfly and 24.46 from the photograph, the butterfly 13.22 from the plant and 16.13 from the glint, the dragonfly 15.02 from the plant, 15.32 from the glint, 5.0 from the woodpecker, 4.07 from the crown while it hovers and 24.62 from the brackets it flies between, the woodpecker 4.61 from the grasses, and the grasses 3.26 from the trunk. The bee stays in its box all through the scene, 4.4 units from its edge at the least. The butterfly is out of it by up to 10.6 units from 0.2 to 1.0 s, before the viewfinder closes at 1.1 s, and both it and the dragonfly leave it for good from 1.8 s.

The scene holds 13 instances and 388 `tween` steps, written by `replay_ecosystem_photo.py` from the tracks of the rig. The habitat is three assets that `export_assets.py` writes from one drawing and the scene stacks at one place, `habitat-back`, `habitat-plant` and `habitat-front`, which carry 17 parts between them. Drawn by headless Chromium at 720 pixels square and 30 frames per second, the 162 frames of the loop equal, pixel for pixel, those of the scene with the habitat as one asset. `top` is the plant, which leans about its foot, and `leaf` inside it takes its role from the scene. `crown`, `tall`, `ears` and `weeds` lean in the wind. `woodpecker` rocks about the tip of its tail, and `woodpecker-eye` inside it is scaled down its height about its middle. `bee`, `butterfly` and `dragonfly` move about a pivot at their place, the dragonfly turning about it as well, `bee-wave` and `butterfly-wave` inside them carry the bob, and `bee-wings`, `butterfly-wings`, `dragonfly-fore` and `dragonfly-hind` beat about the root of the wings. A set of wings that folds is scaled across an axis the asset names. Every asset gives an axis as an angle from 0° up to 180°, since the engine at `9fa35d6` writes a negative one as `rotate(--84)`, which no renderer reads. `main` of `svgoat` at `a78ba8b` writes it right. The picture is the three assets a second time, `inside` the card and shrunk by their `pose` about the middle of the box, which each asset names as its origin and its pivot, with every part posed where it stands at the shot and no step on it. The 32 steps on the four brackets, the glint, the card and the check equal those of `sample-photo` step for step, and the other 356 move the parts of the habitat. The dragonfly and the butterfly end the scene out of the frame, and the seam of the scene brings them back to their places.

The scene is compared with `ecosystem-photo-motion.svg` in the same way as the sample photo, over its loop of 5.4 s.

| Span of the loop | Frames | Frames with a pixel apart | Worst frame |
| --- | --- | --- | --- |
| brackets come in, 0 to 1.72 s | 52 | 46 | 0.08 % of the pixels |
| shot, 1.72 to 2.4 s | 20 | 20 | 0.09 % |
| photograph, 2.4 to 3.35 s | 29 | 29 | 1.03 %, at 2.73 s |
| brackets leave, 3.35 to 4.05 s | 21 | 21 | 0.23 % |
| check and rest, 4.05 to 5 s | 28 | 28 | 0.15 % |
| seam, 5 to 5.4 s | 12 | 6 | 0.15 % |

`plans/animations/collection/proof/` holds the clip of the scene `ecosystem-photo.mp4` and the comparison `ecosystem-photo-replay-comparison.mp4`.

Label photo. The scene `label-photo` plays C8 on the engine at `4cf07a5`, and the scene `labelled-sample-photo` plays C6 for a plant that has a label. Luca approved both on their clips. The name plate (`name-plate`) stands at (36, 154) behind the plant and shows from (24, 116) to (48, 151) over the mound. In C8 four small brackets (`fine-bracket`) stand on the box (19, 111) to (53, 156). They grow about their corners from 0.5 s, 3 units outside their places, close on them by 1.1 s, open 1 unit and shut 1 unit past their places at the shot at 1.72 s, and shrink to nothing from 3.35 s over 0.25 s. The small glint (`fine-glint`) pops at (41.5, 122.5), and the photograph flies from there to its place, the one of the sample photo, holding the whole plate at 1.16 of its size. Glint, photograph, check and the sway of the plant keep the tracks of the sample photo. `labelled-sample-photo` is the scene `sample-photo` with the plate drawn before the plant and a second picture, the plate, behind the plant inside the card. The scenes hold 44 and 36 tween steps on 10 and 11 instances.

| Span of the loop | Frames | Worst frame of `label-photo` | Worst frame of `labelled-sample-photo` |
| --- | --- | --- | --- |
| brackets, 0 to 1.72 s | 52 | 0.06 % of the pixels | 0.08 % |
| shot, 1.72 to 2.4 s | 20 | 0.05 % | 0.09 % |
| photograph, 2.4 to 3.35 s | 29 | 0.79 %, at 2.67 s | 0.97 %, at 2.73 s |
| brackets leave, 3.35 to 4.05 s | 21 | 0.18 % | 0.23 % |
| check and rest, 4.05 to 5 s | 28 | 0.17 % | 0.14 % |
| seam, 5 to 5.4 s | 12 | 0.17 % | 0.14 % |

`plans/animations/collection/proof/` holds the clips `label-photo.mp4` and `labelled-sample-photo.mp4` and the comparisons `label-photo-replay-comparison.mp4` and `labelled-sample-photo-replay-comparison.mp4`.

Detail photo. The scenes `detail-photo-leaf`, `detail-photo-flower`, `detail-photo-herbivory` and `detail-photo-refuge` play C7 on the engine at `4cf07a5`, written by `replay_detail_photo.py`. Luca approved all four on their clips. Each keeps the plant of the sample photo and the beats of the label photo, with the small brackets 5 units outside the box of its feature and the small glint inside their top right corner. What a variant adds to the plant is one instance named `feature`, placed by the foot of the plant and turned about it by the sway of the plant. `flower-head` and `monarch` stand in front of the plant and `eggs` behind it. The caterpillar chomps from 0.2 s, 0.65 s and 1.1 s. Each time both layers of its head (`head-under`, `head-over`) nod 34° in 0.12 s and come back in 0.3 s, and one of its bites (`bite-0` to `bite-2`) pops open as the head comes down, the nearest first. The picture of each photograph is a drawing of its own (`detail-leaf`, `detail-flower`, `detail-herbivory`, `detail-refuge`), the scene about the feature at the size the card takes it, cut at the room of the card by a `clipPath` inside the drawing, since the engine cuts nothing at the edge of an instance. The theme holds the role `bloom` for the flower head, the bands of the caterpillar and the eggs. The table gives the worst frame of each span against the rig of the scene, as the share of the pixels that lie far apart.

| Span of the loop | Frames | `detail-photo-leaf` | `detail-photo-flower` | `detail-photo-herbivory` | `detail-photo-refuge` |
| --- | --- | --- | --- | --- | --- |
| brackets, 0 to 1.72 s | 52 | 0.06 % | 0.09 % | 0.11 % | 0.09 % |
| shot, 1.72 to 2.4 s | 20 | 0.06 % | 0.08 % | 0.12 % | 0.09 % |
| photograph, 2.4 to 3.35 s | 29 | 0.54 %, at 2.73 s | 0.80 %, at 2.73 s | 1.11 %, at 2.73 s | 0.92 %, at 2.67 s |
| brackets leave, 3.35 to 4.05 s | 21 | 0.15 % | 0.17 % | 0.20 % | 0.18 % |
| check and rest, 4.05 to 5 s | 28 | 0.13 % | 0.15 % | 0.17 % | 0.17 % |
| seam, 5 to 5.4 s | 12 | 0.13 % | 0.15 % | 0.16 % | 0.16 % |

`plans/animations/collection/proof/` holds a clip per scene, `detail-photo-leaf.mp4`, `detail-photo-flower.mp4`, `detail-photo-herbivory.mp4` and `detail-photo-refuge.mp4`, and beside each its comparison with the rig, named with `-replay-comparison`.

Wrap. The scene `leaf-wrap` plays C12 on the engine at `4cf07a5`, written by `replay_wrap.py`. Luca approved it on its clip. It holds three instances, the filter, the leaf inside it and the check, and 22 `tween` steps. The filter is the asset `folding-filter`, which carries eleven parts, one per panel of the fold. `mouth-back` and `mouth` are the two layers above the top fold, and `lid` is the mouth turned down. `band` is the strip between the top fold and the seal fold, and it carries `lid`. The band turned down is cut at the side folds into `seal`, `seal-left` and `seal-right`, the outer two inside the parts `left` and `right`, so each folds with its side. `left-over` and `right-over` are the sides turned over. A part that folds scales across its axis, which is level unless an `axis` anchor turns it, as it does for the sides. A closed part keeps a millionth of its span, since a tween multiplies the span it finds, and the engine writes that span as 0. The leaf goes into the part `mouth`, which holds the `front` group and the `inside` anchor. The back layer of the mouth is a part of its own, since the engine at `9fa35d6` draws a contained instance behind a part that holds both layers (`upstream/svgoat-contained-behind-part-back.md`). Every clip path sits inside the part it cuts. The table gives the worst frame of each span against the rig of the scene, as the share of the pixels that lie far apart.

| Span of the loop | Frames | `leaf-wrap` |
| --- | --- | --- |
| tap and slide, 0 to 1 s | 30 | 0.17 % |
| top folds down, 1 to 1.6 s | 18 | 0.14 % |
| band folds down, 1.6 to 2.2 s | 18 | 0.11 % |
| left side, 2.2 to 2.8 s | 18 | 0.07 % |
| right side, 2.8 to 3.5 s | 21 | 0.08 % |
| check and rest, 3.5 to 4.5 s | 30 | 0.02 % |
| seam, 4.5 to 4.9 s | 12 | 0.11 % |

`plans/animations/collection/proof/` holds the clip `leaf-wrap.mp4` and the comparison `leaf-wrap-replay-comparison.mp4`.

Tube and scan. The scene `tube-scan` plays C13 on the engine at `4cf07a5`, written by `replay_tube.py`. Luca approved it on its clip. It holds nine instances, the tube, the packet inside it, the cap, the four brackets of the scanner, its line and the check, 38 `tween` steps, one `fade` step and one `camera` step. The tube is the asset `tube`, whose part `body` holds the shell and the code plate as its `front` and carries the `inside` anchor where the packet rests, so the packet is drawn behind the shell and dips with it. The scene opens with `camera = { target = "packet", zoom = 1.0 }`. The asset `packet` carries `anchor-focus` 64 units below its centre, where the middle of the frame is while the packet waits above the mouth, so the frame opens 58 units above the one it ends on. The `camera` step then brings the camera onto the `anchor-focus` of the tube, the middle of the last frame, from 0.75 s to 1.35 s on `GLIDE`. The engine reads the end of a camera move from the instance of its target at the end of the step, parts left out, so the dip of the tube is a tween on `body` and the focus stays outside that part. The cap is an instance of its own, `vented-cap`, and takes the dips of the tube as tweens of its own. Its `fade` step shows it from 1.6 to 1.7 s, just before it swings in, so a closer framing ahead of the scene shows none of it. The scanner is four instances of `scan-bracket` and one of `scan-line`. Two tweens may not drive one channel of an instance at one time, so the tip of the packet moves it across and turns it, and its lift and its fall share the other track. The build warns `OutOfBounds` for the cap, which waits outside the frame, and for the packet, which stands whole inside the frame the camera shows (`upstream/svgoat-out-of-bounds-ignores-camera.md`). Both loops were captured as those of the leaf cut were.

| Span of the loop | Frames | Frames with a pixel apart | Worst frame |
| --- | --- | --- | --- |
| rest, 0 to 0.5 s | 15 | 0 | 0 pixels |
| tip, drop and camera, 0.5 to 1.7 s | 36 | 15 | 1,381 of 518,400 pixels |
| cap, 1.7 to 2.9 s | 36 | 9 | 2,817 pixels |
| scan, 2.9 to 4.4 s | 45 | 7 | 393 pixels |
| check and rest, 4.4 to 5.4 s | 30 | 3 | 17 pixels |
| seam, 5.4 to 5.8 s | 12 | 0 | 0 pixels |

The pixels apart are thin outlines of the packet, the cap and the brackets while they move fast. `plans/animations/collection/proof/` holds the clip `tube-scan.mp4` and the comparison `tube-scan-replay-comparison.mp4`.

Box preserve. The scene `box-preserve` plays C14 on the engine at `4cf07a5`, written by `replay_box.py`. Luca approved it on its clip. It holds 13 instances, the box, the tube, the code plate of the box, the lid, the four brackets of the scanner, its line, three snowflakes and the check, and 57 `tween` steps. Nothing is drawn `inside` anything, since the tube lies in front of the dry ice and behind the code plate, so the draw order of the instances is the depth. The asset `box` holds the wall as its part `wall` and the pellets beside it, and the scene binds `wall` to `accent` while the pellets keep ink. The asset `loaded-tube` is the capped tube with the packet as its part `packet`, placed and turned about its middle, with `role = "second"` for the tube and `packet` bound to `accent`. The assets `code-plate` and `box-lid` take `accent` as their role. The box, the plate and the lid stand at `scale = 1.2` and the tube at 0.48, and the engine keeps every stroke at its width under the scale of an instance. The dip of the box is a chain of tweens on the box, the plate, the tube and the lid each, which start where the fall of the tube and the descent of the lid end. The scanner is four instances of `fine-bracket` and one of `scan-line` at 0.404 of its drawing, and each snowflake is an instance of `snowflake` with one chain that grows it and one that drifts and turns it. The build warns `OutOfBounds` for the lid, which waits outside the frame, from 0 s to 3.40 s. The replay stands against the rig as follows, over 177 frames of 720 pixels square at 30 frames per second.

| Span of the loop | Frames | Frames with a pixel apart | Worst frame |
| --- | --- | --- | --- |
| rest, 0 to 0.5 s | 15 | 0 | 0 pixels |
| scan, 0.5 to 2.1 s | 48 | 41 | 321 of 518,400 pixels |
| tip and drop, 2.1 to 3.2 s | 33 | 10 | 3,130 pixels |
| lid, 3.2 to 4.0 s | 24 | 2 | 836 pixels |
| cold and check, 4.0 to 5.5 s | 45 | 13 | 167 pixels |
| seam, 5.5 to 5.9 s | 12 | 0 | 0 pixels |

The pixels apart are thin outlines of the tube and the lid while they move fast, and through the scan the edge of the paper outline of the one bracket that stands on the wall of the box. `plans/animations/collection/proof/` holds the clip `box-preserve.mp4`, the comparison `box-preserve-replay-comparison.mp4` and the contact sheet `box-preserve-contact.png`.

Box freeze. The scene `box-freeze` plays Freeze on the engine at `4cf07a5`, written by `replay_freezer.py`. Luca approved it on its clip. It holds 12 instances, the freezer, the box, the door, the four brackets of the scanner, its bar, three snowflakes and the check, and 43 `tween` steps. Nothing is drawn `inside` anything, and the draw order of the instances is the depth, the box in front of the freezer and the door in front of the box. The asset `packed-box` is the whole end of C14 in one drawing with its colours bound in the asset, backed with paper inside its cavity so the wall of the freezer does not show through the box while it crosses it. The scene scales it by the pose of its instance, `scale_x` and `scale_y` of 0.4167, which shrinks the strokes with the drawing, where the `scale` of an instance would keep them at their width. The door is the asset `freezer-door` hung at the top of its hinge, and its swing is a chain of tweens on its `scale_x` alone, from −0.11 through zero to 1, so it passes through the pose that shows it edge on. The shake of the freezer is a chain of tweens across on the freezer, the box and the door each. The scanner is four instances of `fine-bracket` and one of `scan-bar`, a bar of the light stroke with a paper outline, since a light stroke of ink does not show on the ink freezer. At 3.30 s the door stands widest on the far side of its hinge, at a `scale_x` of −0.2, and its paper outline ends 0.7 units inside the left edge of the frame. The build gives the scene no warning. The replay stands against the rig as follows, over 177 frames of 720 pixels square at 30 frames per second.

| Span of the loop | Frames | Frames with a pixel apart | Worst frame |
| --- | --- | --- | --- |
| rest, 0 to 0.5 s | 15 | 15 | 1,129 of 518,400 pixels |
| scan, 0.5 to 2.1 s | 48 | 48 | 1,668 pixels |
| box, 2.1 to 3.1 s | 30 | 30 | 5,211 pixels |
| door, 3.1 to 4.0 s | 27 | 20 | 2,412 pixels |
| cold and check, 4.0 to 5.5 s | 45 | 13 | 167 pixels |
| seam, 5.5 to 5.9 s | 12 | 3 | 1,664 pixels |

The pixels apart at rest, through the scan and at the seam are the horizontal edges of the waiting box. Its middle waits at 78.5 units, half a pixel between two rows at 720 pixels, and there the replay spreads each horizontal edge over two rows while the rig keeps it on one. Its vertical edges match to the pixel. The others are thin outlines of the box and the door while they move fast. `plans/animations/collection/proof/` holds the clip `box-freeze.mp4`, the comparison `box-freeze-replay-comparison.mp4`, the contact sheet `box-freeze-contact.png` and the still `box-freeze-display.png`, the display with the door open and shut.

Box retrieve. The scene `box-retrieve` plays Retrieve on the engine at `4cf07a5`, written by `replay_freezer.py` beside the scene of Freeze. Luca approved it on its clip. The two scenes share the freezer, the box, the door and the scanner, nine instances with the tracks of each scene on them, and Retrieve adds the check alone, 34 `tween` steps in all. The door opens by a chain of tweens on its `scale_x` from 1 through zero to −0.2 and back to −0.11, and the freezer, the box and the door give 2 units to the left as it starts. At 2.55 s the door stands widest on the far side of its hinge, at a `scale_x` of −0.2, with its paper outline 0.7 units inside the left edge of the frame as in Freeze. The build gives the scene no warning. The replay stands against the rig as follows, over 162 frames of 720 pixels square at 30 frames per second.

| Span of the loop | Frames | Frames with a pixel apart | Worst frame |
| --- | --- | --- | --- |
| rest, 0 to 0.5 s | 15 | 0 | 0 pixels |
| scan, 0.5 to 2.1 s | 48 | 9 | 541 of 518,400 pixels |
| door, 2.1 to 2.8 s | 21 | 20 | 3,229 pixels |
| box, 2.8 to 3.8 s | 30 | 30 | 1,129 pixels |
| check, 3.8 to 5.0 s | 36 | 36 | 1,131 pixels |
| seam, 5.0 to 5.4 s | 12 | 4 | 1,664 pixels |

The pixels apart from the slide of the box to the seam are the horizontal edges of the box at rest beside the freezer, on the half pixel it waits on in Freeze. The others are thin outlines of the door while it swings and of the brackets of the scanner. `plans/animations/collection/proof/` holds the clip `box-retrieve.mp4`, the comparison `box-retrieve-replay-comparison.mp4` and the contact sheet `box-retrieve-contact.png`.

Blade clean. The scene `blade-clean` plays Clean the blade on the engine at `4cf07a5`, written by `replay_clean.py`. Luca approved it on its clip. It holds nine instances, the scalpel, the sheet, two drops, the wash bottle, three sparkles and the check, and 47 `tween` steps. The sheet is one instance of the asset `wipe` through the whole scene. Its upper half is the part `flap`, which closes onto the fold line by a tween on its `scale_y` from 1 to a millionth, and its lower half carries the outline of the folded paper. The part stands at the root of the asset, where every asset of the collection draws its parts. The engine at `9fa35d6` poses a part that sits inside a group with a `transform` about a shifted place (`upstream/svgoat-part-pivot-under-moved-group.md`), which pull request 29 of `svgoat` fixes, and `a1280a0` holds it. The build adds two `OutOfBounds` warnings, one for the bottle, which waits outside the frame, and one for the paper, which falls out of it. The warning of the paper starts at 3.00 s, the end of the first stroke of the wipe, where the halo of the paper stands 0.5 units past the left edge of the frame, which is the tolerance of the check. With a stroke 0.001 units shorter it starts at 4.00 s, in the fall. The replay stands against the rig as follows, over 176 frames of 720 pixels square at 30 frames per second.

| Span of the loop | Frames | Frames with a pixel apart | Worst frame |
| --- | --- | --- | --- |
| rest, 0 to 0.5 s | 15 | 0 | 0 pixels |
| wet, 0.5 to 2.0 s | 45 | 42 | 4,576 of 518,400 pixels |
| fold, 2.0 to 2.65 s | 20 | 4 | 154 pixels |
| wipe, 2.65 to 3.7 s | 31 | 8 | 1,923 pixels |
| toss, 3.7 to 4.45 s | 23 | 15 | 664 pixels |
| check, 4.45 to 5.45 s | 30 | 30 | 74 pixels |
| seam, 5.45 to 5.85 s | 12 | 2 | 115 pixels |

The worst frames are those of the bottle as it comes in, from 0.63 s to 0.8 s, and of the paper as it hops back, at 3.13 s and 3.17 s, thin outlines of things that move fast. `plans/animations/collection/proof/` holds the clip `blade-clean.mp4`, the comparison `blade-clean-replay-comparison.mp4`, the contact sheet `blade-clean-contact.png` and the strip of the fold `blade-clean-fold.png`.

## Choreographies

| Choreography | APS key | Roles | `svgoat` motions | Probe result |
| --- | --- | --- | --- | --- |
| `label` | container labelling (C0) | container, label | `set-state`, `move` | not probed, the label cannot stay attached once the tube moves |
| `scan` | slot filled by QR | target | `scan` | works on `box`, the beam is invisible on a tube whose label is a separate instance |
| `place-into` | placement, storage, coolant load | item, container | `move` with `lift` | the item passes behind the container, then shows through the closed lid |
| `seal` | container sealing | container, closure | `cap-on` | works only for the cap part built into `tube` |
| `photograph` | photograph | camera, subject | `snap` | works on one whole instance and draws a closed frame, a paper flash and a card with a chevron. C5 and C6 play the look Luca approved as `tween` steps on drawings of APS |
| `confirm` | manual confirmation | target | `done` | works |
| `harvest` | harvesting | source, part, tool, catcher | `move`, `set-state`, `fade` | readable, and below the D2 bar (blades cross-fade, the leaf translates) |
| `package` | packaging | item, wrapper | `move`, `fade`, `set-state` | readable, and below the D2 bar (the fold is a cross-fade) |
| `cool` | coolant present | container | `cold` | works |
| `arrive` | root run opens | collector, site | `move`, `set-state` | not probed |
| `geoposition` | geopositioning | instrument, position | `pulse`, `move`, `settle` | not probed, needs two new drawings |
| `present` | none (C10 staging) | tool, container | `move`, `settle` | not probed |
| `next-sample` | repeated step | none | `fade` | not probed |

`place-into`, `seal`, `scan`, `photograph`, `confirm` and `cool` are generic and belong in `svgoat`. `harvest`, `package`, `label`, `arrive`, `geoposition` and `present` start in APS and move upstream once a second user appears.

## Drawings

| Drawing | Scenes | Origin | Parts, states, anchors | Open work |
| --- | --- | --- | --- | --- |
| `tube` | 1, 8, 11, 12 | `svgoat` | states `open`, `capped`, anchor `label` | cap as its own drawing, visible wrapped content |
| `qr-label` | 1, 8, 11, 12 | `svgoat` | states `blank`, `coded` | must ride its container, and shows only where the template expects that container to be scanned |
| `box` | 2, 12 | `svgoat` | states `open`, `closed`, anchors `inside`, `label` | content hidden by the walls and the lid, hinged lid |
| `person` | 3, 4 | `svgoat` | states `standing`, `walking`, `crouching`, `carrying` | none |
| `check-mark`, `snowflake`, `loop-arrow` | all | `svgoat` | indicators | none |
| `scissors` | 8, 9 | new, generic | parts `blade-a`, `blade-b`, anchors `pivot`, `bite` | probe draft uses two states |
| `scalpel` | 8, 9 | new, generic | one rigid part, anchor `bite` | none |
| `gouge` | 8, 9 | new, generic | one rigid part, anchor `bite` at the edge of the blade, origin and pivot at that edge | `gouge()` in `plans/animations/style/style_sheet.py`, approved by Luca, held 45° off the trunk and pushed down the flank. Asset `gouge` written by `export_assets.py` |
| `pin` | 3 | new, generic | anchor `origin` at the tip | none |
| `signal-rings` | 3 | new, generic indicator | three rings | none |
| `vented-cap`, `solid-cap` | 11 | new, generic | anchor `origin` at the seat | depends on gap 4 |
| `dewar` | 2, 12 | new, generic | states `closed` (the default) and `open`, anchors `inside`, `label`, part `cap`, fog in both states, the symbol of the cryogen, an optional code plate | `dewar()` in `plans/animations/style/style_sheet.py`, approved by Luca. The sheet sets the symbol in a system font, and its letter outlines are still to draw |
| `sun`, `storm-cloud` | C4, later | new, generic | none | deferred (D4) |
| `plant` | 5 to 11 | new, APS | parts `stem`, `leaf`, `flower`, `fruit`, `root`, a `cut` anchor on every part that can be collected, states `planted`, `lifted` | every staging approved by Luca, the motion of the root cut is approved by Luca with a scalpel in `plans/animations/style/root-cut-motion.svg` and with scissors in `plans/animations/style/root-scissors-cut-motion.svg`, the motion of the fruit cut with scissors in `plans/animations/style/fruit-scissors-cut-motion.svg` and with a scalpel in `plans/animations/style/fruit-scalpel-cut-motion.svg`, and the motion of the leaf cut with a scalpel in `plans/animations/style/leaf-scalpel-cut-motion.svg` |
| `sapling` | 5 to 11 | new, APS | one whole piece, states `planted`, `lifted` | scene 9 plays without a tool, the sapling lifts out unaided |
| `tree` | 5 to 11 | new, APS | parts `top`, the trunk that bends about its foot, `crown` in it, and `bark`, the strip that turns on the far end of its cut, with the points `cut` at its upper end, `end` at its far end and `bark` at its middle | `tree()` in `plans/animations/style/style_sheet.py`, approved by Luca with its staging, and with the motion of its cut in the clip `plans/animations/collection/proof/bark-cut-gouge-model-comparison.mp4`. Asset `tree` written by `export_assets.py` |
| `filter` | 10, 11 | new, APS | parts per fold panel, states `open`, `folded` | asset `folding-filter` with eleven parts, written by `export_assets.py`. Luca approved its fold |
| generic drawing of the root asset model | slot rows of the template graph | new, generic | none | `asset_model()` in `plans/animations/style/kind_icons.py`, approved by Luca |
| kind icons | cards of the template graph | new, generic | one per typed template table, on a grid of 24 units | `plans/animations/style/kind_icons.py`, all eighteen approved by Luca |
| `habitat` | 3, 4 | new, APS | parts `top`, the plant that leans about its foot, `leaf` in it, which takes its role from the scene, `crown`, `tall`, `ears` and `weeds`, which lean in the wind, `woodpecker`, which rocks about the tip of its tail, `woodpecker-eye` in it, which shuts, `bee`, `butterfly`, `dragonfly`, each about its place, `bee-wave` and `butterfly-wave` for their bob, and `bee-wings`, `butterfly-wings`, `dragonfly-fore` and `dragonfly-hind`. One drawing serves a wild site and a botanical garden | `habitat()` in `plans/animations/style/style_sheet.py`, approved by Luca in the clip `plans/animations/collection/proof/ecosystem-photo.mp4` |
| `name-plate` | 5, 7 | new, APS | origin and pivot at the foot of its post | `name_plate()` in `plans/animations/style/style_sheet.py`, a post 4 units wide under a plate of 24 by 15 units with two written lines, in `accent`. It stands at (36, 154) behind the plant, 10.9 units from the leaf and the stem, its post sunk into the mound. Approved by Luca in the clips of `label-photo` and `labelled-sample-photo` |
| `flower-head` | 6 | new, APS | origin and pivot at the foot of the plant, in frame units | `bloom_head()` in `plans/animations/style/style_sheet.py`, the head of the flower in `bloom`, drawn over the plant |
| `monarch` | 6 | new, APS | origin and pivot at the foot of the plant, in frame units, parts `head-under` and `head-over`, which nod about the middle of the segment behind the head, and `bite-0` to `bite-2`, which grow about their middles | `feeding()` in `plans/animations/style/style_sheet.py`, a monarch caterpillar on the upper edge of the dark leaf with three bites ahead of its head |
| `eggs` | 6 | new, APS | origin and pivot at the foot of the plant, in frame units | `eggs()` in `plans/animations/style/style_sheet.py`, seven ladybird eggs in `bloom`, drawn before the plant |
| `detail-leaf`, `detail-flower`, `detail-herbivory`, `detail-refuge` | 6 | new, APS | origin and pivot at the middle of the card | `detail_picture()` in `plans/animations/style/style_sheet.py`, the picture of each detail photo, cut at the room of the card |
| `dry-ice`, `liquid-nitrogen`, `silica` | 2, 12 | new, APS | coolant content drawings | a cryogenic liquid supplies the symbol its vessel shows (N₂, Ar), requirement `ANIMRS-R-20261204-5` |

## Growing pains in svgoat

Each row is a candidate upstream change. "Blocks" means the scene cannot be drawn correctly today. "Blocks D2" means the scene is drawable only below the motion quality bar.

| # | Gap | Hits | Effect | Proposal |
| --- | --- | --- | --- | --- |
| 1 | no attachment of one instance to another | 1, 8, 11, 12 | blocks, the label needs its own parallel `move` | `attach` an instance to an anchor of another instance |
| 2 | no containment or clipping | 2, 11, 12 | blocks, the tube shows through the closed lid, the filter never appears inside the tube | an `inside` region per asset that clips its content |
| 3 | drawing order is declaration order only | 11, 12 | blocks `place-into` | order derived from containment, or a layer per step |
| 4 | the closure is a part of `tube` | 11 | blocks the vented cap | closure as its own asset seated on the `mouth` anchor |
| 5 | no composite animation with roles | all | every scene repeats the same steps with new coordinates | composite animations declared over roles and stage marks |
| 6 | a scene retypes its entry state | all | 12 scenes repeat the cast by hand | a scene continues from the exit state of another scene |
| 7 | every cast or shot change warns at a join | 4 → 5, 11 → 12 | `--deny-warnings` is unusable | a declared cut per join, shot presets or a camera move |
| 8 | no generic tween on an instance or a part | 9, 10, 11, 12 | blocks D2, scissor blades, the fold, the cap turn and the lid are cross-fades | `tween` for rotate, scale and translate on a root or a part, with keyframed overshoot |
| 9 | colours are resolved to literal hex | all | blocks D3, no dark scheme, no app theme | emit `var(--role, #hex)` |
| 10 | class, keyframe and pattern names are global | the template playlist next to a step scene | two inlined scenes overwrite each other | a per-scene prefix |
| 11 | one state set per asset | 11, 8 | `tube` cannot be capped and loaded independently | several named state groups |
| 12 | `scan` hides behind a separate label instance | 11 | the beat is invisible | follows from gap 1 |
| 13 | no seam for an infinite repeat | step scene | the loop jumps from exit to entry | a fade or a hold at the seam |
| 14 | no allow-list for asset SVG | drawings stored as rows (D1) | blocks D1, `<script>`, `on*` attributes, `<foreignObject>` and external `href` pass through `xml::convert` | sanitise elements and attributes at asset load |
| 15 | the CLI registers no custom animation | probe only | APS choreographies need the library | covered by gap 5 |
| 16 | no stroke draw-on, no path morph, no travel along a path, no secondary motion | 1, 9, 10 | blocks D2, the QR code cannot draw in, the leaf cannot flutter, the stalk cannot recoil | `draw-on` over stroke dash, motion along a path, a `recoil` or spring easing |
| 17 | a paint role is fixed in the asset | 5 to 12 | blocks D10, the collected part cannot take `sample` and a subject cannot take its colour | a scene binds a role to an instance or to a named part |
| 18 | a part cannot leave its drawing | 9 | blocks D10, every piece needs a drawing of its own | `detach` a named part at an anchor, the part travels as an instance and the drawing keeps its stump |
| 19 | a choreography names a concrete drawing | 8, 9 | scissors and scalpel need two choreographies | a slot takes any drawing that offers the named anchors (`bite`), and plays the act of that drawing (close, slice) |
| 20 | the `cold` indicator is one fixed motion | 2, 12 | the cold cue of `plans/animation-style.md` cannot be drawn | several flakes on paths of their own around the bounds of the instance, once Luca confirms the cue |
| 21 | an instance outside the view box warns | 8, 9 | `check_bounds` raises `OutOfBounds` at every instant an instance is not whole inside the view box, so a tool that waits outside the frame and the finger rings Luca accepted past the edge fail `--deny-warnings` | no warning for an instance that enters or leaves, or a declared entrance and exit |
| 22 | the camera join has one easing | the joins of D14 | `Join::Camera` always moves on `Easing::SMOOTH`, and the join Luca chose moves on `GLIDE` | an easing on the camera join |
| 23 | a released part cannot land inside a container | 9 | `release` appends the freed instance after every other, so it is drawn in front of the `front` of the filter. `place-into`, the one way into a container, plays its own lift, carry and drop | a `release` that names the container, or a step that puts a free instance inside a container at the pose it has |
| 24 | nothing grows from nothing | every scene that ends on the check | a `tween` multiplies the scale it finds, so an instance posed at scale 0 stays there. The `done` indicator pops from 0.2 at an even pace, and the approved check pops from 0 to 1.18 on `ARRIVE` | a scale that a step sets outright, not requested while the stand-in holds |
| 25 | the seam fades at an even pace | every scene that loops through a seam | the fade of a seam has no curve and starts when the timeline ends | an easing on the seam, not requested since M9 names none |
| 26 | `snap` has one look | 4 to 8 | `snap` draws a closed frame along the view box of its subject, a paper flash over that box and a small card with a chevron. The photograph Luca approved on the clip of C6 has brackets in the stroke of the frame, a glint and a card that holds its subject reduced | the look of `snap` taken from the project. Not requested, since the engine registers the composites of a project (`src/composite.rs`), and the second photograph scene on the engine shows what a composite of `tween` steps leaves uncovered |
| 27 | overlapping tweens play as linear pieces | 5 | `tween` steps that overlap on one instance add up, and their sum is written as linear pieces about 1/30 s long, so a fall eased on one curve sideways and on another downwards lies up to 0.95 units from the two curves | not requested, the pieces read as the curves |

The `player` crate already builds `svgoat` for the browser, so run-time composition (D1) needs no new target.

State at `9fa35d6`, read from the exported tree. Gaps 1, 2, 4 to 10, 12 to 14 and 17 to 20 are closed. Gap 3 is closed for attached and contained instances, and every other instance draws in declaration order. Gap 15 is closed for composites, which load from TOML, and a new `Animation` needs Rust. Gap 16 is closed for the draw-on and the spring easing, and has no travel of an instance along a path and no path morph. Gap 11 is open. Rows 21 and 22 come from the probe of that commit.

Pull request #26 of `svgoat` (branch `frame-entrances` at `bcad1e2`, on `camera`) answers row 22, and row 21 for a tool that stands whole inside the frame between its entrance and its exit. An instance takes `enters = true` and `exits = true`, and a playlist entry takes `easing` beside `camera`. Built from that commit with both flags on the scissors, the replay still warns from 1.85 to 2.00 s. The check tests the box of the whole drawing once it has turned, and that box passes the top edge by 3.5 units while the scissors wind up. The ink of the scissors stays 2.6 units inside the frame, measured on the frame Chrome draws at 10 pixels per unit. The scene of the scalpel passes `check --deny-warnings` there with both flags on the scalpel.

Pull request #28 (branch `painted-bounds` at `9f5abf2`, open on `frame-entrances`) tests the convex hull of what a drawing paints, strokes included, in place of its turned box. Built from that commit, the three leaf scenes pass `check --deny-warnings` with both flags on the tool, and the scenes it builds are byte for byte those of #26. The hull counts the paper outline of a drawing. At the wind-up the hull of the scissors lies 0.16 units inside the top edge, and the check allows 0.5 units past an edge, so the scissors pass with 0.66 units to spare. `manifest.json` lists the hulls of every asset and holds 290,763 bytes for this project, against 101,508 bytes from #26.

Raising the path of the scissors of the leaf cut on that commit shows two properties of the flags. Raised by 15.78 units or more, the scissors are never whole inside the frame, and the warning spans the scene from 0.00 to 4.60 s with both flags set. The fruit cut with scissors is of that kind, since its finger rings pass the top edge for as long as they are in the scene, so that part of row 21 is open. Raised by 4.62 to 15.77 units, the hull of the scissors passes the top edge by 4.5 to 15.6 units at the wind-up and nothing warns, since `enters` covers every instant before the first one that finds the tool whole inside.

Pull request #27 (branch `contain-step` at `044c374`, open on `frame-entrances`) adds a `contain` step that puts a free item inside a container at the pose it has, the proposal of row 23. The section "First composite" holds its trial on the leaf cut. #27 and #28 both change `src/scene.rs`, and the diff of #28 applies to the tree of #27 with no reject. Built together, the leaf cuts with `release` and `contain` pass `check --deny-warnings`. Rows 23 to 25 come from the replay of the leaf cut.

## Phases

1. `svgoat` closes gaps 1 to 9, 13, 14 and 16 to 19, which block scenes 1, 2, 9 to 12 and decisions D1, D2, D3, D9 and D10.
2. APS designs the drawings table of D1.
3. Draw the APS drawings and the generic ones in the probe project, one contact sheet per drawing for review.
4. Write the choreographies against roles and stage marks, one contact sheet per scene for review against D2.
5. Measure composition of the 12-scene playlist in the browser, the condition of D1.
6. Compose scenes from a template's slots and step kinds, with the basic collection template as the first fixture.
7. Show the playlist on the template and the scene in `StepPanel`, with the user setting of D6, once the procedure runner work in this repository has landed.

## Waiting on

| Dependency | Owner | State |
| --- | --- | --- |
| the 20 gaps | `svgoat` session | closed at `9fa35d6` but for gap 11 and parts of gaps 3, 15 and 16, in twelve open pull requests stacked on `main` |
| gaps 21 and 22 | `svgoat` session | answered by pull request #26 at `bcad1e2`, a commit past the engine of D13, but for a tool that is never whole inside the frame. The wind-up of the scissors still warns there, and pull request #28 at `9f5abf2` clears it on the three leaf scenes |
| gap 23 | `svgoat` session | requirement `ANIMRS-R-20261205-3` delivered, pull request #27 at `044c374` meets it on both leaf cuts, and each scene carries the free leaf it replaces as a hidden group |
| gap 26 | `svgoat` session | not requested. Both photograph scenes play on the engine with the same 32 `tween` steps on the four brackets, the glint, the card and the check. A composite of the project can hold those steps, since it expands inner steps over the instances a scene binds to its roles. It creates no instance, so each scene would still list those seven instances and the picture with their starting poses. The requirement is written on Luca's word |
| a tool slot on the pairing photo and on the cut | `asset-procedure-schema` session | not delivered. The built basic template names no cutting tool (`harvesting_procedure_templates` holds `sample_source` and `sample`), and the app needs a slot whose drawing offers `bite` to compose C10 and C11 (D10) |
| the drawings table | `asset-procedure-schema` session | requirement `ANIMRS-R-20261204-3` delivered, an asset model per collected part names a drawing and a part of it |
| the symbol of a coolant | `asset-procedure-schema` session | requirement `ANIMRS-R-20261204-5` delivered, the asset model of a cryogenic liquid carries the symbol its vessel shows |
| the features herbivory and refuge of a detail photo | `asset-procedure-schema` session | requirement `ANIMRS-R-20261205-4` delivered, the feature of a detail photo step takes those two values beside the six of the stakeholder document, and the app can read which feature a step names. The app can play only the leaf and the flower without it. That session reports that Luca widened the requirement there into a record of an interaction between species, with the other organism, its life stage, the kind of interaction and the organism acted on, noted as I1 to I4 in its `plans/field-collection-build.md`. A step would then feature kinds of interaction, and the kind a step features would pick the scene. No model change comes before the advanced template |
| a camera join between two scenes whose casts differ | `svgoat` session | delivered. Requirement `upstream/svgoat-camera-join-across-casts.md`, requested on Luca's word through `upstream_launch` (request `f6fabff9`) and merged by him as pull request #32 of `svgoat`, commit `4cf07a5` of `main`. Both playlists of the project use it |
| a camera join that closes in on the outgoing scene before the switch | `svgoat` session | delivered. Requirement `upstream/svgoat-camera-join-closing-on-outgoing-scene.md`, sent on Luca's word through `upstream_launch` (request `9e708abe`) and merged by him as pull request #33 of `svgoat`, commit `bd164db` of `main`. Both playlists of the project use it for the join from C11 to C12 |
| a declared fade through paper between two playlist scenes | `svgoat` session | not requested. Requirement `upstream/svgoat-playlist-declared-fade-through-background.md` written. The playlists of the project play the fade through paper around Clean the blade from an entry with `to`, `fade-out` and `dissolve`, which needs no more of the engine. The restart of the playlist from C14 to C6 is the one join of the first composite still without an entry |
| fades that run while the camera of a join moves | `svgoat` session | delivered. Requirement `upstream/svgoat-camera-join-dissolve-during-move.md`, sent on Luca's word through `upstream_launch` (request `feb66008`) and merged by him as pull request #34 of `svgoat`. Both playlists of the project use it for the joins from C5 to C6 and into C11 |
| the next scene of a dissolve cut at its own frame | `svgoat` session | delivered. Finding `upstream/svgoat-dissolve-shows-next-scene-outside-its-frame.md`, sent on Luca's word through `upstream_launch` (request `5f472cd4`) and merged by him as pull request #37 of `svgoat`, commit `16578bc` of `main`. The brackets of C6 stay unseen during the move from C5 |
| the next scene of a dissolve at its own stroke widths | `svgoat` session | delivered. Finding `upstream/svgoat-dissolve-next-scene-strokes-follow-zoom.md`, sent on Luca's word through `upstream_launch` and merged by him as pull request #38 of `svgoat`, commit `b31e20a` of `main`. The tube of L3 stands single during the move from L2 |

Luca named the scalpel as the usual cutting tool, since one small blade is easier to clean with ethanol than scissors.

Proposed without a question, to change on request. The default cut part is a leaf. The label printer of C0 is not drawn. The per-sample loop restarts at C6 when the ecosystem photo still applies.
