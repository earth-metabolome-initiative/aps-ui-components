"""Writes the svgoat scenes of the injection on the LC-MS, every pose and beat read from the rigs of the motion proofs."""

import functools

import replay
import replay_balance
import replay_freezer
import replay_tube
from replay import grown, initial, placed
from replay_balance import slid, swollen
from replay_freezer import folded
from replay_sample_photo import dropped, tossed

import bead_milling as motion
import lcms_forms as forms
import lcms_motion as rigs


def vial_box_retrieve():
    """Returns the scene that takes the vial box out of its freezer, on every beat of the scene that takes the packed box out."""
    _, place = forms.cold_box()
    return replay_freezer.retrieve("vial-box-retrieve", "deep-freezer", ("shut-vial-box", place, 1.0))


def instruments(parts=None):
    """Returns the chromatograph beside the mass spectrometer, each where its drawing stands in the frame, the parts of the chromatograph in the poses they are given."""
    return [
        {"id": "chromatograph", "asset": "liquid-chromatograph", "at": list(forms.CHROMATOGRAPH[:2])} | ({"parts": parts} if parts else {}),
        {"id": "spectrometer", "asset": "mass-spectrometer", "at": list(forms.SPECTROMETER[:2])},
    ]


def system_scan():
    """Returns the scene that reads the code of the LC-MS system, the chromatograph beside the mass spectrometer under the scanner of an instrument, and the check. The holder of the chromatograph is hidden, since the sampler stays empty until the holder is set in it."""
    tracks = {told: track for told, track, _ in rigs.system_scan_tracks()}
    finder, reading = replay_balance.scanner(tracks, forms.CHROMATOGRAPH_PLATE, rigs.SCAN_FADE)
    check, popping = replay.confirmed(tracks["confirm"], rigs.SCAN_FADE, rigs.SYSTEM_CHECK)
    empty = {"holder": {"opacity": 0.0}}
    return replay.staged("system-scan", rigs.SCAN_FADE, rigs.SCAN_RESET, [*instruments(empty), *finder, check], [*reading, *popping])


def travels(track, ends):
    """Returns the steps that bring the camera onto the point of each of these instances in turn, one over each stretch of the rig that moves its camera."""
    moving = [(before, after) for before, after in zip(track.stops, track.stops[1:]) if before.values != after.values and before.easing != motion.STEP]
    return [
        {"animation": "camera", "targets": [end], "start": before.seconds, "end": after.seconds, "params": {"easing": replay.curve(before.easing)}}
        for (before, after), end in zip(moving, ends, strict=True)
    ]


def vial_place():
    """Returns the scene that sets the first vial in the holder. The box is drawn first, then the holder with the mark of the place it gives, the vial seen from its side under the scanner of the tube, the vial seen from above and the check, under the camera that travels from the box to the vial and on to the holder."""
    tracks = {told: track for told, track, _ in rigs.vial_place_tracks()}
    tweens = functools.partial(replay.tweens, fade=rigs.PLACE_FADE)
    taken, shown, given, _ = rigs.place_spots()
    box = {"id": "box", "asset": "open-vial-box", "at": [float(rigs.PLACE_VIEWS[0]), 0.0]}
    holder = {"id": "holder", "asset": "vial-holder", "at": [float(rigs.PLACE_VIEWS[2]), float(rigs.PLACE_HOLDER)]}
    beat = initial(tracks["beat"], grown).size
    mark = {"id": "mark", "asset": "place-mark", "at": list(given), "role": "second", "pose": {"scale_x": beat, "scale_y": beat}}
    side = {"id": "vial", "asset": "aliquot-vial", "at": list(shown), "role": "second", "part_roles": {"extract": "sample"}, "pose": {"scale_x": 1.0, "scale_y": initial(tracks["show"], swollen).span}}
    finder, reading = replay_tube.scanner(tracks, (float(rigs.PLACE_VIEWS[1]), float(rigs.PLACE_SCAN_DOWN)), rigs.PLACE_FADE)
    size, span = initial(tracks["grow"], grown).size, initial(tracks["flip"], swollen).span
    cap = {"id": "cap", "asset": "vial-top", "at": list(taken), "role": "second", "pose": {"scale_x": size, "scale_y": size * span}}
    check, popping = replay.confirmed(tracks["confirm"], rigs.PLACE_FADE, rigs.PLACE_CHECK_AT)
    carrying = [*tweens("cap", tracks["carry"], placed), *tweens("cap", tracks["grow"], grown), *tweens("cap", tracks["flip"], swollen)]
    steps = [*carrying, *tweens("vial", tracks["show"], swollen), *reading, *tweens("mark", tracks["beat"], grown), *popping, *travels(tracks["camera"], ["vial", "holder"])]
    staged = replay.staged("vial-place", rigs.PLACE_FADE, rigs.PLACE_RESET, [box, holder, mark, side, *finder, cap, check], steps)
    return staged | {"camera": {"target": "box", "zoom": 1.0}}


def holder_dock():
    """Returns the scene that sets the holder back in the chromatograph. The chromatograph stands alone, its holder as far from its place as it waits and its door as far open as its rig starts it, both parts of its drawing, under the check."""
    tracks = {told: track for told, track, _ in rigs.holder_dock_tracks()}
    tweens = functools.partial(replay.tweens, fade=rigs.DOCK_FADE)
    slide, lower = initial(tracks["slide"], tossed), initial(tracks["lower"], dropped)
    parts = {
        "holder": {"translate_x": slide.across, "translate_y": lower.down, "rotate": slide.turn},
        "door": {"scale_x": initial(tracks["swing"], folded).size, "scale_y": 1.0},
    }
    instrument = {"id": "chromatograph", "asset": "liquid-chromatograph", "at": [float(forms.CHROMATOGRAPH[0] + rigs.DOCK_PLACE), float(forms.CHROMATOGRAPH[1])], "parts": parts}
    check, popping = replay.confirmed(tracks["confirm"], rigs.DOCK_FADE, rigs.DOCK_CHECK_AT)
    docking = [*tweens("chromatograph", tracks["slide"], tossed, "holder"), *tweens("chromatograph", tracks["lower"], dropped, "holder")]
    shutting = [*tweens("chromatograph", tracks["swing"], folded, "door"), *tweens("chromatograph", tracks["slam"], placed)]
    return replay.staged("holder-dock", rigs.DOCK_FADE, rigs.DOCK_RESET, [instrument, check], [*docking, *shutting, *popping])


def spread(seconds, values):
    """Returns the pose of a line that keeps its height at a share of its length, which starts a thousandth of it, since a tween multiplies the length it finds."""
    return folded(seconds, [max(values[0], replay.UNGROWN)])


def shown(target, track):
    """Returns the steps that show and hide a target as its track of how see-through it is says, each stretch of it a fade. The target stays as hidden as its track starts until its first step."""
    return [
        {"animation": "fade", "targets": [target], "start": before.seconds, "end": after.seconds, "params": {"from": before.values[0], "to": after.values[0], "easing": replay.curve(before.easing)}}
        for before, after in zip(track.stops, track.stops[1:])
        if before.easing != motion.STEP and before.values != after.values
    ]


def sequence_start(polarity="positive"):
    """Returns the scene that starts the injection sequence under the polarity of a method. The LC-MS system is drawn first, then the ions where they leave the source, the sticks of the survey spectrum, the stick of its precursor, the sticks of the fragment spectrum and the baseline at the sizes they start from, and the check."""
    tracks = {told: track for told, track, _ in rigs.sequence_tracks()}
    tweens = functools.partial(replay.tweens, fade=rigs.RUN_FADE)
    foot, (start, _) = list(forms.spectrum_foot()), forms.ION_WAY
    ions, flying = [], []
    for index in range(rigs.RUN_IONS):
        name, size = f"ion-{index}", initial(tracks[f"glow{index}"], grown).size
        ions.append({"id": name, "asset": f"ion-{polarity}", "at": list(start), "role": "sample", "pose": {"scale_x": size, "scale_y": size}})
        flying += [*tweens(name, tracks[f"fly{index}"], slid), *tweens(name, tracks[f"glow{index}"], grown)]
    raised = (("survey", "survey-spectrum", "survey", "surveyed"), ("precursor", "precursor-stick", "pick", "surveyed"), ("fragments", "fragment-spectrum", "fragments", "broken"))
    sticks = [{"id": name, "asset": drawing, "at": foot, "pose": {"scale_x": 1.0, "scale_y": initial(tracks[track], swollen).span}} for name, drawing, track, _ in raised]
    rising = [step for name, _, track, lit in raised for step in (*shown(name, tracks[lit]), *tweens(name, tracks[track], swollen))]
    width = initial(tracks["base"], spread).size
    base = {"id": "baseline", "asset": "spectrum-base", "at": foot, "pose": {"scale_x": width, "scale_y": 1.0}}
    check, popping = replay.confirmed(tracks["confirm"], rigs.RUN_FADE, rigs.RUN_CHECK_AT)
    steps = [*tweens("chromatograph", tracks["dip"], swollen, "needle"), *flying, *rising, *shown("baseline", tracks["drawn"]), *tweens("baseline", tracks["base"], spread), *popping]
    return replay.staged(f"sequence-start-{polarity}", rigs.RUN_FADE, rigs.RUN_RESET, [*instruments(), *ions, *sticks, base, check], steps)


def data_push():
    """Returns the scene that pushes the data to the cloud. The LC-MS system is drawn first, then the sticks of the fragment spectrum and its baseline, which are sent and shrunk alike about the middle of the baseline, the cloud at the size it starts from, and the check."""
    tracks = {told: track for told, track, _ in rigs.data_push_tracks()}
    tweens = functools.partial(replay.tweens, fade=rigs.PUSH_FADE)
    drawn = {"fragments": "fragment-spectrum", "baseline": "spectrum-base"}
    spectrum = [{"id": name, "asset": drawing, "at": list(forms.spectrum_foot())} for name, drawing in drawn.items()]
    sent = [step for name in drawn for step in (*tweens(name, tracks["send"], placed), *tweens(name, tracks["shrink"], grown))]
    size = initial(tracks["bloom"], grown).size
    store = {"id": "cloud", "asset": "cloud", "at": list(rigs.PUSH_CLOUD), "pose": {"scale_x": size, "scale_y": size}}
    check, popping = replay.confirmed(tracks["confirm"], rigs.PUSH_FADE, rigs.PUSH_CHECK_AT)
    return replay.staged("data-push", rigs.PUSH_FADE, rigs.PUSH_RESET, [*instruments(), *spectrum, store, check], [*sent, *tweens("cloud", tracks["bloom"], grown), *popping])


if __name__ == "__main__":
    replay.write(
        {
            "vial-box-retrieve": vial_box_retrieve(),
            "system-scan": system_scan(),
            "vial-place": vial_place(),
            "holder-dock": holder_dock(),
            "sequence-start-positive": sequence_start("positive"),
            "sequence-start-negative": sequence_start("negative"),
            "data-push": data_push(),
        }
    )
