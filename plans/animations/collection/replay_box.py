"""Writes the svgoat scenes of the box of dry ice, the tube laid in it and the tube taken out of it, every pose and beat read from the rigs of the motion proofs."""

import copy

import replay
from replay import grown, initial, turned

import motion_proof as proof
import replay_label_photo as label
import style_sheet as style
from replay_sample_photo import dropped, tossed


def box(tracks, fade):
    """Returns the box with its dry ice and the code plate on its face, and the steps that move them with what lands on the box or pulls at it. The plate is an instance of its own, drawn after the tube that lies behind it."""
    wall = {"id": "box", "asset": "box", "at": list(style.boxed(style.BOX_MOUTH)), "scale": style.BOX_SIZE, "part_roles": {"wall": "accent"}}
    plate = {"id": "plate", "asset": "code-plate", "at": list(style.boxed(style.BOX_PLATE[:2])), "scale": style.BOX_SIZE, "role": "accent"}
    return wall, plate, [*replay.tweens("box", tracks["catch"], dropped, fade=fade), *replay.tweens("plate", tracks["catch"], dropped, fade=fade)]


def tube(tracks, fade):
    """Returns the tube at the place it lies in, as far above it and as far turned as its tracks start it, and the steps that play them and move it with the box."""
    shown = {
        "id": "tube",
        "asset": "loaded-tube",
        "at": list(style.boxed(style.BOX_LAID)),
        "scale": style.BOX_SIZE * style.BOX_TUBE,
        "role": "second",
        "part_roles": {"packet": "accent"},
        "pose": {"translate_y": initial(tracks["fall"], dropped).down, "rotate": initial(tracks["tip"], turned).turn},
    }
    playing = [*replay.tweens("tube", tracks["fall"], dropped, fade=fade), *replay.tweens("tube", tracks["tip"], turned, fade=fade), *replay.tweens("tube", tracks["catch"], dropped, fade=fade)]
    return shown, playing


def lid(tracks, fade, carried=True):
    """Returns the lid at the mouth of the box, as far from it and as far turned as its tracks start it, and the steps that play them and, where the box carries it, move it with the box."""
    swing, lower = initial(tracks["swing"], tossed), initial(tracks["lower"], dropped)
    shown = {
        "id": "lid",
        "asset": "box-lid",
        "at": list(style.boxed(style.BOX_MOUTH)),
        "scale": style.BOX_SIZE,
        "role": "accent",
        "pose": {"translate_x": swing.across, "translate_y": lower.down, "rotate": swing.turn},
    }
    playing = [*replay.tweens("lid", tracks["swing"], tossed, fade=fade), *replay.tweens("lid", tracks["lower"], dropped, fade=fade)]
    return shown, playing + (replay.tweens("lid", tracks["catch"], dropped, fade=fade) if carried else [])


def scanner(tracks, fade):
    """Returns the small brackets of the scanner of the box and its line at the sizes they start from, and the steps that grow them, sweep the line down the code plate and shrink them."""
    view = style.box_view()
    brackets, framing = label.viewfinder(tracks, view, "fine-bracket", fade)
    size = initial(tracks["beam"], grown).size
    reach = (view[2] - view[0]) / 2 - style.BOX_SCAN_INSET
    beam = {
        "id": "beam",
        "asset": "scan-line",
        "at": [(view[0] + view[2]) / 2, style.box_sweep()[0]],
        "scale": reach / style.SCAN_REACH,
        "pose": {"scale_x": size, "scale_y": size},
    }
    return [*brackets, beam], [*framing, *replay.tweens("beam", tracks["beam"], grown, fade=fade), *replay.tweens("beam", tracks["sweep"], dropped, fade=fade)]


def preserve():
    """Returns the scene that lays the tube in the box, the box drawn first, then the tube, the code plate of the box, the lid, the scanner, the snowflakes and the check."""
    fade = proof.BOX_FADE
    tracks = {told: track for told, track, _ in proof.box_tracks()}
    wall, plate, dipping = box(tracks, fade)
    load, laying = tube(tracks, fade)
    cover, closing = lid(tracks, fade)
    finder, reading = scanner(tracks, fade)
    flakes, drifting = replay.snowing(tracks, style.PRESERVE_FLAKES, fade)
    check, popping = replay.confirmed(tracks["confirm"], fade, style.BOX_CHECK)
    instances = [wall, load, plate, cover, *finder, *flakes, check]
    return replay.staged("box-preserve", fade, proof.BOX_RESET, instances, [*dipping, *laying, *closing, *reading, *drifting, *popping])


def shrunk(track, share):
    """Returns a track whose every value is a share of the one it copies."""
    small = copy.deepcopy(track)
    for stop in small.stops:
        stop.values = tuple(share * value for value in stop.values)
    return small


def close_scanner(tracks, fade, share, seen=style.closed_in):
    """Returns the brackets of the scanner of the tube and its line in the world of a scene, at the share of their size that the camera undoes once it has closed in on the tube, and the steps that grow them, sweep the line down the code and shrink them. A place of the close frame lies in the world where `seen` says, in the world of the box unless another is given."""
    left, top, right, bottom = style.SCAN_VIEW
    view = (*seen((left, top)), *seen((right, bottom)))
    near = tracks | {told: shrunk(track, share) for told, track in tracks.items() if told.startswith("corner") or told == "sweep"}
    brackets, framing = label.viewfinder(near, view, "scan-bracket", fade)
    size = initial(tracks["beam"], grown).size
    beam = {
        "id": "beam",
        "asset": "scan-line",
        "at": list(seen((style.TILE / 2, style.SCAN_SWEEP[0]))),
        "scale": share,
        "pose": {"scale_x": size, "scale_y": size},
    }
    finder = [bracket | {"scale": share} for bracket in brackets]
    return [*finder, beam], [*framing, *replay.tweens("beam", near["beam"], grown, fade=fade), *replay.tweens("beam", near["sweep"], dropped, fade=fade)]


def retrieve():
    """Returns the scene that takes the tube out of the box, the cast of the scene that lays it in without the snowflakes, the scanner of the tube and the check drawn for the framing the camera closes in on, and the step that closes the camera in on the tube."""
    fade = proof.UNBOX_FADE
    share = style.BOX_SIZE * style.BOX_TUBE
    tracks = {told: track for told, track, _ in proof.unbox_tracks()}
    wall, plate, giving = box(tracks, fade)
    load, rising = tube(tracks, fade)
    cover, opening = lid(tracks, fade, carried=False)
    finder, reading = close_scanner(tracks, fade, share)
    check, popping = replay.confirmed(tracks["confirm"], fade, style.closed_in(style.SCAN_CHECK))
    check["scale"] *= share
    start, end = proof.UNBOX_CLOSE
    closing = {"animation": "camera", "targets": ["tube"], "start": start, "end": end, "params": {"zoom": style.box_close()[1], "easing": replay.curve(proof.GLIDE)}}
    instances = [wall, load, plate, cover, *finder, check]
    return replay.staged("tube-retrieve", fade, proof.UNBOX_RESET, instances, [*giving, *rising, *opening, *reading, *popping, closing])


if __name__ == "__main__":
    replay.write({"box-preserve": preserve(), "tube-retrieve": retrieve()})
