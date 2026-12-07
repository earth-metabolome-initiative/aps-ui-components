"""Rigs and stages of the scenes of the injection on the LC-MS, on the tracks and the beats of the motion proofs."""

import lcms_forms as forms
import motion_proof as proof
import style_sheet as style
from motion_proof import ARRIVE, GLIDE, GRAVITY, SWAY, Track, motion

SCAN_START = 0.7
SCAN_CHECK = 2.4
SCAN_FADE = 4.0
SCAN_RESET = 4.2
SCAN_LOOP = 4.4
SCAN_KEYS = (0.4, 1.2, 1.6, 3.0)
SYSTEM_CHECK = (176, 76)
PLACE_VIEWS = (-520, -260, 0)
PLACE_HOLDER = forms.HOLDER_LOWERED
PLACE_SCAN_DOWN = 52
PLACE_CHECK_AT = (PLACE_VIEWS[2] + 214, 24)
PLACE_LIFTED = 1.5
PLACE_BEAT = 1.3
PLACE_LIFT = (0.4, 0.65)
PLACE_OUT = (0.7, 1.4)
PLACE_TURN = (1.45, 1.6, 1.75)
PLACE_SCAN = 1.8
PLACE_BACK = (3.3, 3.45, 3.6)
PLACE_VIEW = (3.65, 4.35)
PLACE_OVER = (4.0, 4.85)
PLACE_MARKED = 3.95
PLACE_LOWER = (4.9, 5.15)
PLACE_CHECK = 5.25
PLACE_FADE = 6.25
PLACE_RESET = 6.45
PLACE_LOOP = 6.65
PLACE_KEYS = (0.68, 2.65, 4.4, 5.7)
DOCK_PLACE = 40
DOCK_AWAY = 88
DOCK_SOONER = 1.5
DOCK_OPEN = -0.6
DOCK_WIDER = -0.7
DOCK_CHECK = 2.85
DOCK_CHECK_AT = (206, 40)
DOCK_FADE = 4.0
DOCK_RESET = 4.2
DOCK_LOOP = 4.4
DOCK_KEYS = (0.4, 1.2, 2.08, 3.4)
RUN_REACH = 14
RUN_DIP = (0.5, 0.75, 0.95, 1.2)
RUN_IONS = 4
RUN_FLIGHTS = (1.3, 0.3, 10)
RUN_FLIGHT = (0.12, 0.8, 0.1)
RUN_GATHER = 0.2
RUN_BASE = (1.8, 2.1)
RUN_SURVEY = 2.1
RUN_PICK = (3.0, 1.15)
RUN_CLEAR = (3.5, 3.7)
RUN_FRAGMENTS = 3.75
RUN_SHOW = 0.05
RUN_CHECK = 4.9
RUN_CHECK_AT = (214, 30)
RUN_FADE = 5.9
RUN_RESET = 6.1
RUN_LOOP = 6.3
RUN_KEYS = (0.85, 2.8, 4.3, 5.4)
PUSH_CLOUD = (166, 28)
PUSH_POP = 0.4
PUSH_SEND = (0.9, 1.7)
PUSH_KEPT = 0.3
PUSH_GONE = 1.85
PUSH_SWELL = 1.14
PUSH_CHECK = 2.4
PUSH_CHECK_AT = (214, 28)
PUSH_FADE = 4.0
PUSH_RESET = 4.2
PUSH_LOOP = 4.4
PUSH_KEYS = (0.7, 1.35, 1.85, 3.0)


def system_scan_tracks():
    """Returns every animated property of the scene that reads the code of the LC-MS system as (name, track, declaration). The scanner reads the code plate of the chromatograph and the check pops."""
    top, bottom = style.freeze_sweep(forms.CHROMATOGRAPH_PLATE)
    scan = proof.scan_tracks(style.freeze_view(forms.CHROMATOGRAPH_PLATE), bottom - top, SCAN_START, SCAN_RESET)
    confirm = proof.pop(SCAN_CHECK).jump(SCAN_RESET, 0.0)
    scene = Track(1.0).hold(SCAN_FADE).to(SCAN_RESET, 0.0, easing=SWAY).to(SCAN_LOOP, 1.0, easing=SWAY)
    return [*scan, ("confirm", confirm, motion.size), ("scene", scene, motion.opacity)]


def system_scan_stage(moved):
    """Returns the scene that reads the code of the LC-MS system, given what poses everything that moves. The sampler of the chromatograph is empty, since the holder is set in it two scenes on. The small brackets of the scanner stand at the corners of its view around the code plate of the chromatograph with its line at the top of its sweep, and the check stands over the mass spectrometer."""
    view = style.freeze_view(forms.CHROMATOGRAPH_PLATE)
    start = ((view[0] + view[2]) / 2, style.freeze_sweep(forms.CHROMATOGRAPH_PLATE)[0])
    beam = style.group(moved("sweep", moved("beam", style.scan_bar(style.freeze_reach()))), f"translate({style.point(start)})")
    done = style.group(moved("confirm", style.check((0, 0), style.CHECK_SIZE)), f"translate({style.point(SYSTEM_CHECK)})")
    return forms.lcms_system(forms.unloaded) + style.scanner_brackets(view, moved) + beam + done


def system_scan_keys():
    """Returns what holds everything that moves in the scene that reads the code of the LC-MS system at each of its four key poses."""
    return [proof.held(system_scan_tracks(), seconds) for seconds in SCAN_KEYS]


def place_spots():
    """Returns where the scene that places the first vial takes it from in its box, shows it from its side and sets it down in the holder, in the world of that scene, and how many times larger than in its box the vial shows from its side."""
    across, down = forms.places(*forms.BOX_GRID, forms.VIAL_BOX_FIRST)[0, 0]
    taken = (PLACE_VIEWS[0] + across, down)
    half, tall, _ = forms.SCREW_CAP
    shown = (PLACE_VIEWS[1] + forms.ALIQUOT_NECK[0], forms.ALIQUOT_NECK[1] - tall / 2)
    across, down = forms.places(*forms.HOLDER_GRID, forms.HOLDER_FIRST)[0, 0]
    return taken, shown, (PLACE_VIEWS[2] + across, PLACE_HOLDER + down), half / forms.PLACE[0]


def vial_place_tracks():
    """Returns every animated property of the scene that sets the first vial in the holder as (name, track, declaration). The camera opens on the vial box seen from above, which stands two frames to the left of the holder. The first vial lifts out of its cell and comes close while the camera travels with it, and turns from its cap to its side. The scanner reads its code. The vial turns back to its cap, the camera travels on to the holder, where a mark shows the place the vial is given, and the vial follows, comes down into that place and the check pops."""
    taken, shown, given, near = place_spots()
    out = tuple(there - here for there, here in zip(shown, taken))
    over = tuple(there - here for there, here in zip(given, taken))
    lifts, lifted = PLACE_LIFT
    leaves, arrives = PLACE_OUT
    turns, edge, sideways = PLACE_TURN
    returns, thin, capped = PLACE_BACK
    pans, framed = PLACE_VIEW
    departs, lands = PLACE_OVER
    lowers, seated = PLACE_LOWER
    carry = Track(0.0, 0.0).hold(leaves).to(arrives, *out, easing=GLIDE).hold(departs).to(lands, *over, easing=GLIDE).jump(PLACE_RESET, 0.0, 0.0)
    grow = Track(1.0).hold(lifts).to(lifted, PLACE_LIFTED, easing=ARRIVE).hold(leaves).to(arrives, near, easing=GLIDE)
    grow = grow.hold(departs).to(lands, PLACE_LIFTED, easing=GLIDE).hold(lowers).to(seated, 1.0, easing=GRAVITY)
    flip = Track(1.0).hold(turns).to(edge, 0.0, easing=GLIDE).hold(thin).to(capped, 1.0, easing=ARRIVE)
    show = Track(0.0).hold(edge).to(sideways, 1.0, easing=ARRIVE).hold(returns).to(thin, 0.0, easing=GLIDE)
    camera = Track(-PLACE_VIEWS[0]).hold(leaves).to(arrives, -PLACE_VIEWS[1], easing=GLIDE).hold(pans).to(framed, -PLACE_VIEWS[2], easing=GLIDE).jump(PLACE_RESET, -PLACE_VIEWS[0])
    beat = proof.pop(PLACE_MARKED).to(PLACE_MARKED + 0.5, PLACE_BEAT, easing=SWAY).to(PLACE_MARKED + 0.7, 1.0, easing=SWAY).jump(PLACE_RESET, 0.0)
    confirm = proof.pop(PLACE_CHECK).jump(PLACE_RESET, 0.0)
    scene = Track(1.0).hold(PLACE_FADE).to(PLACE_RESET, 0.0, easing=SWAY).to(PLACE_LOOP, 1.0, easing=SWAY)
    top, bottom = style.SCAN_SWEEP
    moves = [("camera", camera, motion.across), ("carry", carry, motion.shift), ("grow", grow, motion.size), ("flip", flip, proof.swell), ("show", show, proof.swell), ("beat", beat, motion.size)]
    return [*moves, *proof.scan_tracks(style.SCAN_VIEW, bottom - top, PLACE_SCAN, PLACE_RESET), ("confirm", confirm, motion.size), ("scene", scene, motion.opacity)]


def vial_place_stage(moved):
    """Returns the scene that sets the first vial in the holder, in the frame it ends on, given what poses everything that moves. The holder stands in that frame with the mark of the place it gives and the check over it, the vial seen from its side stands a frame to its left with the scanner of the tube around its code, and the vial box stands open a frame further with its first cell empty. The vial seen from above lies on its cell of the box, in the groups that carry it, size it and turn it, and the camera holds them all."""
    taken, shown, given, _ = place_spots()
    spots = forms.places(*forms.BOX_GRID, forms.VIAL_BOX_FIRST)
    crate = style.group(forms.vial_box([place for place in spots if place != (0, 0)]), f"translate({PLACE_VIEWS[0]} 0)")
    lifted = style.group(moved("carry", moved("grow", moved("flip", forms.caps([(0, 0)])))), f"translate({style.point(taken)})")
    upright = style.group(forms.aliquot_vial(), f"translate({style.point((PLACE_VIEWS[1] - shown[0], -shown[1]))})")
    side = style.group(moved("show", upright), f"translate({style.point(shown)})")
    finder = style.group(style.tube_finder(moved), f"translate({PLACE_VIEWS[1]} {PLACE_SCAN_DOWN})")
    holder = style.group(forms.vial_holder(), f"translate({PLACE_VIEWS[2]} {PLACE_HOLDER})")
    mark = style.group(moved("beat", forms.place_mark()), f"translate({style.point(given)})")
    done = style.group(moved("confirm", style.check((0, 0), style.CHECK_SIZE)), f"translate({style.point(PLACE_CHECK_AT)})")
    return moved("camera", crate + holder + mark + side + finder + lifted + done)


def vial_place_keys():
    """Returns what holds everything that moves in the scene that sets the first vial in the holder at each of its four key poses."""
    return [proof.held(vial_place_tracks(), seconds) for seconds in PLACE_KEYS]


def holder_dock_tracks():
    """Returns every animated property of the scene that sets the holder back in the chromatograph as (name, track, declaration), on the beats of the scene that puts the box into the freezer, as much sooner as that scene spends on its scan. The holder waits beside the chromatograph, draws back and tilts a little, slides onto its place under the arm, comes down onto it and levels. The door opens a little wider, swings shut through the pose that shows it edge on, and the chromatograph shakes under it. The check pops."""
    lean, pull, home, level = (beat - DOCK_SOONER for beat in proof.FREEZE_SLIDE)
    lifted, down = (beat - DOCK_SOONER for beat in proof.FREEZE_LOWER)
    wider, swung, shut = (beat - DOCK_SOONER for beat in proof.DOOR_MOVES)
    lift = style.FREEZE_WAIT[1] - style.FREEZE_SHELF[1]
    slide = Track(DOCK_AWAY, 0.0).hold(lean).to(pull, DOCK_AWAY + proof.FREEZE_BACK, proof.FREEZE_TILT, easing=SWAY).to(home, 0.0, -proof.FREEZE_TILT, easing=GLIDE)
    slide = slide.to(level, 0.0, 0.0, easing=SWAY).jump(DOCK_RESET, DOCK_AWAY, 0.0)
    lower = Track(lift).hold(lifted).to(down, 0.0, easing=GRAVITY).jump(DOCK_RESET, lift)
    swing = Track(DOCK_OPEN).hold(wider).to(swung, DOCK_WIDER, easing=SWAY).to(shut, 1.0, easing=GRAVITY).jump(DOCK_RESET, DOCK_OPEN)
    slam = Track(0.0).hold(shut).to(shut + 0.08, proof.DOOR_SLAM, easing=ARRIVE).to(shut + 0.4, 0.0, easing=SWAY)
    confirm = proof.pop(DOCK_CHECK).jump(DOCK_RESET, 0.0)
    scene = Track(1.0).hold(DOCK_FADE).to(DOCK_RESET, 0.0, easing=SWAY).to(DOCK_LOOP, 1.0, easing=SWAY)
    moves = [("slide", slide, proof.roll), ("lower", lower, motion.lift), ("swing", swing, proof.fold), ("slam", slam, motion.across)]
    return [*moves, ("confirm", confirm, motion.size), ("scene", scene, motion.opacity)]


def holder_dock_stage(moved):
    """Returns the scene that sets the holder back in the chromatograph, given what poses everything that moves. The chromatograph stands alone, far enough from the left edge of the frame for its open door, the holder on its place in the groups that slide it and lower it about its middle, the door in the group that folds it about its hinge, and the check at the top right."""
    pivots = forms.sampler_pivots()

    def part(name, drawing):
        if name == "holder":
            return moved("lower", style.hinged(moved, pivots["holder"])("slide", drawing))
        return style.hinged(moved, pivots["door"])("swing", drawing) if name == "door" else drawing

    instrument = style.group(moved("slam", forms.liquid_chromatograph(part=part)), f"translate({DOCK_PLACE} 0)")
    done = style.group(moved("confirm", style.check((0, 0), style.CHECK_SIZE)), f"translate({style.point(DOCK_CHECK_AT)})")
    return instrument + done


def holder_dock_keys():
    """Returns what holds everything that moves in the scene that sets the holder back in the chromatograph at each of its four key poses."""
    return [proof.held(holder_dock_tracks(), seconds) for seconds in DOCK_KEYS]


def flights(index):
    """Returns the instants at which the ion of an index leaves the source, one flight in as many as there are ions."""
    first, gap, count = RUN_FLIGHTS
    return [first + gap * flight for flight in range(count) if flight % RUN_IONS == index]


def lit(start, end=None):
    """Returns how see-through a drawing is that stays hidden until an instant and shows from it, and hides again from another instant when one is given, since a drawing pressed flat still leaves a hairline."""
    track = Track(0.0).hold(start).to(start + RUN_SHOW, 1.0, easing=motion.LINEAR)
    return track if end is None else track.hold(end).to(end + RUN_SHOW, 0.0, easing=motion.LINEAR)


def sequence_tracks():
    """Returns every animated property of the scene that starts the injection sequence as (name, track, declaration). The needle of the sampler reaches down into the vial and comes back. Ions leave the source one after the other, each swelling and gathering speed as it leaves, flying steadily between the rods to the detector at the speed it gathered and shrinking into it, then coming back unseen for its next flight. The baseline of the spectrum spreads over the mass spectrometer and the sticks of the survey spectrum rise as the first ion lands. The stick of the precursor swells once, the survey spectrum drops, the fragment spectrum rises and the check pops. The baseline and each spectrum stay hidden outside the time they stand."""
    top, tip = forms.ARM_NEEDLE
    down, deep, up, home = RUN_DIP
    swells, flies, fades = RUN_FLIGHT
    _, travel = forms.ION_WAY
    spreads, spread = RUN_BASE
    picked, taller = RUN_PICK
    drops, dropped = RUN_CLEAR
    dip = Track(1.0).hold(down).to(deep, (tip - top + RUN_REACH) / (tip - top), easing=GLIDE).hold(up).to(home, 1.0, easing=GLIDE)
    slope = (1 - GRAVITY[3]) / (1 - GRAVITY[2])
    speed = travel / (flies - RUN_GATHER * (1 - 1 / slope))
    gathered = speed * RUN_GATHER / slope
    moves = [("dip", dip, proof.swell)]
    for index in range(RUN_IONS):
        fly, glow = Track(0.0), Track(0.0)
        starts = flights(index)
        for start, following in zip(starts, [*starts[1:], None]):
            fly = fly.hold(start).to(start + RUN_GATHER, gathered, easing=GRAVITY).to(start + flies, travel, easing=motion.LINEAR)
            glow = glow.hold(start).to(start + swells, 1.0, easing=ARRIVE).hold(start + flies - fades).to(start + flies, 0.0, easing=GLIDE)
            if following is not None:
                fly = fly.to(following, 0.0, easing=motion.LINEAR)
        moves += [(f"fly{index}", fly.jump(RUN_RESET, 0.0), motion.across), (f"glow{index}", glow, motion.size)]
    base = Track(0.0).hold(spreads).to(spread, 1.0, easing=ARRIVE).jump(RUN_RESET, 0.0)
    survey = proof.pop(RUN_SURVEY).hold(drops).to(dropped, 0.0, easing=GLIDE)
    pick = proof.pop(RUN_SURVEY).hold(picked).to(picked + 0.15, taller, easing=SWAY).to(picked + 0.3, 1.0, easing=SWAY).hold(drops).to(dropped, 0.0, easing=GLIDE)
    fragments = proof.pop(RUN_FRAGMENTS).jump(RUN_RESET, 0.0)
    confirm = proof.pop(RUN_CHECK).jump(RUN_RESET, 0.0)
    scene = Track(1.0).hold(RUN_FADE).to(RUN_RESET, 0.0, easing=SWAY).to(RUN_LOOP, 1.0, easing=SWAY)
    moves += [("base", base, proof.fold), ("survey", survey, proof.swell), ("pick", pick, proof.swell), ("fragments", fragments, proof.swell)]
    shows = [("drawn", lit(spreads).jump(RUN_RESET, 0.0)), ("surveyed", lit(RUN_SURVEY - RUN_SHOW, dropped)), ("broken", lit(RUN_FRAGMENTS - RUN_SHOW).jump(RUN_RESET, 0.0))]
    return [*moves, *((name, track, motion.opacity) for name, track in shows), ("confirm", confirm, motion.size), ("scene", scene, motion.opacity)]


def sequence_stage(moved, polarity="positive"):
    """Returns the scene that starts the injection sequence, given what poses everything that moves and the polarity of the method. The LC-MS system stands whole, the needle in the group that stretches it from its top. Every ion lies where it leaves the source, in the groups that fly it and size it, with the sign of the polarity. The sticks of the survey spectrum, the stick of its precursor, the sticks of the fragment spectrum and the baseline stand over the mass spectrometer, each in the group that raises or spreads it about the middle of the baseline and in the group that shows it, and the check stands at the top right."""
    foot = forms.spectrum_foot()
    start, _ = forms.ION_WAY

    def part(name, drawing):
        return style.hinged(moved, (0, forms.ARM_NEEDLE[0]))("dip", drawing) if name == "needle" else drawing

    ions = "".join(style.group(moved(f"fly{index}", moved(f"glow{index}", forms.ion(polarity))), f"translate({style.point(start)})") for index in range(RUN_IONS))
    raised = ((forms.survey_spectrum(), "survey", "surveyed"), (forms.precursor_stick(), "pick", "surveyed"), (forms.fragment_spectrum(), "fragments", "broken"), (forms.spectrum_base(), "base", "drawn"))
    spectrum = "".join(moved(shown, style.hinged(moved, foot)(name, drawing)) for drawing, name, shown in raised)
    done = style.group(moved("confirm", style.check((0, 0), style.CHECK_SIZE)), f"translate({style.point(RUN_CHECK_AT)})")
    return forms.liquid_chromatograph(part=part) + forms.mass_spectrometer(inlet=True) + ions + spectrum + done


def sequence_keys():
    """Returns what holds everything that moves in the scene that starts the injection sequence at each of its four key poses."""
    return [proof.held(sequence_tracks(), seconds) for seconds in RUN_KEYS]


def data_push_tracks():
    """Returns every animated property of the scene that pushes the data to the cloud as (name, track, declaration). The cloud pops over the mass spectrometer. The fragment spectrum leaves its place, rises behind the cloud while it shrinks, and is gone. The cloud swells once as it takes the spectrum in and the check pops."""
    leaves, arrives = PUSH_SEND
    foot = forms.spectrum_foot()
    sunk = PUSH_KEPT * max(forms.FRAGMENTS) / 2
    send = Track(0.0, 0.0).hold(leaves).to(arrives, PUSH_CLOUD[0] - foot[0], PUSH_CLOUD[1] + sunk - foot[1], easing=GLIDE).jump(PUSH_RESET, 0.0, 0.0)
    shrink = Track(1.0).hold(leaves).to(arrives, PUSH_KEPT, easing=GLIDE).to(PUSH_GONE, 0.0, easing=GLIDE).jump(PUSH_RESET, 1.0)
    bloom = proof.pop(PUSH_POP).hold(arrives).to(arrives + 0.15, PUSH_SWELL, easing=SWAY).to(arrives + 0.35, 1.0, easing=SWAY).jump(PUSH_RESET, 0.0)
    confirm = proof.pop(PUSH_CHECK).jump(PUSH_RESET, 0.0)
    scene = Track(1.0).hold(PUSH_FADE).to(PUSH_RESET, 0.0, easing=SWAY).to(PUSH_LOOP, 1.0, easing=SWAY)
    return [("send", send, motion.shift), ("shrink", shrink, motion.size), ("bloom", bloom, motion.size), ("confirm", confirm, motion.size), ("scene", scene, motion.opacity)]


def data_push_stage(moved):
    """Returns the scene that pushes the data to the cloud, given what poses everything that moves. The LC-MS system stands whole with the fragment spectrum on its baseline over the mass spectrometer, in the groups that shrink it about the middle of the baseline and send it. The cloud stands over it in the group that sizes it, and the check at the top right."""
    spectrum = moved("send", style.hinged(moved, forms.spectrum_foot())("shrink", forms.fragment_spectrum() + forms.spectrum_base()))
    store = style.group(moved("bloom", forms.cloud()), f"translate({style.point(PUSH_CLOUD)})")
    done = style.group(moved("confirm", style.check((0, 0), style.CHECK_SIZE)), f"translate({style.point(PUSH_CHECK_AT)})")
    return forms.lcms_system() + spectrum + store + done


def data_push_keys():
    """Returns what holds everything that moves in the scene that pushes the data to the cloud at each of its four key poses."""
    return [proof.held(data_push_tracks(), seconds) for seconds in PUSH_KEYS]
