//! Every event of a finger in every situation of a swipe.

use aps_ui_components::swipe::{Lift, Neighbours, Swipe, Way};

const WIDTH: f64 = 400.0;
const EVERYWHERE: Neighbours = Neighbours { previous: true, next: true, above: true, below: true };
const NOWHERE: Neighbours = Neighbours { previous: false, next: false, above: false, below: false };

/// A swipe whose finger 1 went down at the origin and moved to each point.
fn dragged(points: &[(f64, f64)], neighbours: Neighbours) -> Swipe {
    let mut swipe = Swipe::default();
    swipe.press(1, 0.0, 0.0);
    for &(x, y) in points {
        swipe.drag(1, x, y, neighbours);
    }
    swipe
}

#[test]
fn a_finger_that_barely_moves_taps() {
    let mut swipe = dragged(&[(6.0, 6.0)], EVERYWHERE);
    assert_eq!(swipe.offset(), (0.0, 0.0));
    assert_eq!(swipe.lift(1, WIDTH, EVERYWHERE), Lift::Tap);
    assert_eq!(swipe, Swipe::Idle);
}

#[test]
fn each_way_opens_the_phase_lying_there() {
    for (point, way) in [
        ((-100.0, 5.0), Way::Next),
        ((100.0, 5.0), Way::Previous),
        ((5.0, -100.0), Way::Below),
        ((5.0, 100.0), Way::Above),
    ] {
        let mut swipe = dragged(&[point], EVERYWHERE);
        assert_eq!(swipe.lift(1, WIDTH, EVERYWHERE), Lift::Open(way));
        assert_eq!(swipe, Swipe::Idle);
    }
}

#[test]
fn a_short_swipe_glides_back_without_a_tap() {
    let mut swipe = dragged(&[(-87.0, 0.0)], EVERYWHERE);
    assert_eq!(swipe.offset(), (-87.0, 0.0));
    assert_eq!(swipe.lift(1, WIDTH, EVERYWHERE), Lift::Back);
}

#[test]
fn a_swipe_between_lanes_moves_the_page_up_or_down_only() {
    assert_eq!(dragged(&[(5.0, -87.0)], EVERYWHERE).offset(), (0.0, -87.0));
    assert_eq!(dragged(&[(5.0, 87.0)], EVERYWHERE).offset(), (0.0, 87.0));
}

#[test]
fn a_finger_returning_to_its_point_glides_back_without_a_tap() {
    let mut swipe = dragged(&[(-100.0, 0.0), (0.0, 0.0)], EVERYWHERE);
    assert_eq!(swipe.lift(1, WIDTH, EVERYWHERE), Lift::Back);
}

#[test]
fn the_axis_holds_until_the_finger_lifts() {
    let mut swipe = dragged(&[(-20.0, 5.0), (-30.0, 300.0)], EVERYWHERE);
    assert_eq!(swipe.offset(), (-30.0, 0.0));
    assert_eq!(swipe.lift(1, WIDTH, EVERYWHERE), Lift::Back);
}

#[test]
fn the_page_resists_where_no_phase_lies() {
    let mut swipe = dragged(&[(-200.0, 0.0)], NOWHERE);
    assert_eq!(swipe.offset(), (-32.0, 0.0));
    assert_eq!(swipe.lift(1, WIDTH, NOWHERE), Lift::Back);
}

#[test]
fn the_lift_uses_the_phases_lying_there_at_that_moment() {
    let mut appeared = dragged(&[(-200.0, 0.0)], NOWHERE);
    assert_eq!(appeared.lift(1, WIDTH, EVERYWHERE), Lift::Open(Way::Next));
    let mut vanished = dragged(&[(-200.0, 0.0)], EVERYWHERE);
    assert_eq!(vanished.lift(1, WIDTH, NOWHERE), Lift::Back);
}

#[test]
fn another_finger_changes_nothing() {
    for points in [&[][..], &[(-100.0, 0.0)][..]] {
        let before = dragged(points, EVERYWHERE);
        let mut swipe = before;
        swipe.press(2, 50.0, 50.0);
        swipe.drag(2, 300.0, 0.0, EVERYWHERE);
        assert_eq!(swipe.lift(2, WIDTH, EVERYWHERE), Lift::Ignored);
        swipe.cancel(2);
        assert_eq!(swipe, before);
    }
}

#[test]
fn a_cancelled_finger_opens_nothing() {
    for points in [&[][..], &[(-100.0, 0.0)][..]] {
        let mut swipe = dragged(points, EVERYWHERE);
        swipe.cancel(1);
        assert_eq!(swipe, Swipe::Idle);
        assert_eq!(swipe.lift(1, WIDTH, EVERYWHERE), Lift::Ignored);
    }
}

#[test]
fn an_idle_swipe_ignores_moves_and_lifts() {
    let mut swipe = Swipe::default();
    swipe.drag(1, 100.0, 0.0, EVERYWHERE);
    assert_eq!(swipe.lift(1, WIDTH, EVERYWHERE), Lift::Ignored);
    assert_eq!(swipe, Swipe::Idle);
}

#[test]
fn an_arrow_key_opens_a_phase_only_while_no_finger_is_down() {
    let idle = Swipe::default();
    for (key, way) in [
        ("ArrowRight", Way::Next),
        ("ArrowLeft", Way::Previous),
        ("ArrowDown", Way::Below),
        ("ArrowUp", Way::Above),
    ] {
        assert_eq!(idle.key(key, EVERYWHERE), Some(way));
        assert_eq!(idle.key(key, NOWHERE), None);
        assert_eq!(dragged(&[], EVERYWHERE).key(key, EVERYWHERE), None);
        assert_eq!(dragged(&[(-100.0, 0.0)], EVERYWHERE).key(key, EVERYWHERE), None);
    }
    assert_eq!(idle.key("Enter", EVERYWHERE), None);
}
