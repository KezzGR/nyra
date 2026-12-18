use std::f32::consts::FRAC_PI_2;

use nyra::{Entity, EntityID, World};
use nyra_math::{Quat, Transform, Vec3, Vec4};

fn spawn(world: &mut World) -> EntityID {
    world.spawn(Entity::empty(Transform::default()))
}

fn assert_point_close(actual: Vec4, expected: Vec4) {
    assert!(
        actual.distance(expected) < 1e-5,
        "expected {expected:?}, got {actual:?}"
    );
}

#[test]
fn spawned_entities_can_be_updated_independently() {
    let mut world = World::default();
    let a = spawn(&mut world);
    let b = spawn(&mut world);
    assert_ne!(a, b);

    world.get_mut(a).unwrap().transform.position = Vec3::X;
    world[b].transform.position = Vec3::Y;

    assert_eq!(world[a].transform.position, Vec3::X);
    assert_eq!(world.get(b).unwrap().transform.position, Vec3::Y);
}

#[test]
fn removed_id_stays_invalid_after_another_spawn() {
    let mut world = World::default();
    let old = spawn(&mut world);
    world.despawn(old);
    let new = spawn(&mut world);

    assert!(world.get(old).is_none());
    assert!(world.get_mut(old).is_none());
    world.despawn(old);
    world.despawn_only(old);
    world.clear_parent(old);
    assert!(world.get(new).is_some());
}

#[test]
#[should_panic(expected = "Entity not found")]
fn indexing_a_removed_entity_panics() {
    let mut world = World::default();
    let id = spawn(&mut world);
    world.despawn(id);
    let _ = &world[id];
}

#[test]
fn model_matrix_applies_child_then_parent_then_root() {
    let mut world = World::default();
    let root = spawn(&mut world);
    let parent = spawn(&mut world);
    let child = spawn(&mut world);
    world[root].transform.position = Vec3::new(10.0, 0.0, 0.0);
    world[parent].transform.rotation = Quat::from_rotation_z(FRAC_PI_2);
    world[parent].transform.scale = Vec3::new(2.0, 3.0, 1.0);
    world[child].transform.position = Vec3::X;
    world.set_parent(child, parent);
    world.set_parent(parent, root);

    let model = world.model_matrix(child);
    // The local origin moves one unit along X, scales to two, then rotates onto Y.
    assert_point_close(model * Vec4::W, Vec4::new(10.0, 2.0, 0.0, 1.0));
    let tip = Vec4::new(0.0, 1.0, 0.0, 1.0);
    assert_point_close(model * tip, Vec4::new(7.0, 2.0, 0.0, 1.0));
}

#[test]
fn reparenting_and_detaching_preserve_local_transform() {
    let mut world = World::default();
    let a = spawn(&mut world);
    let b = spawn(&mut world);
    world[a].transform.position = Vec3::X;
    world[b].transform.position = Vec3::Y;
    let rotation = Quat::from_rotation_x(0.5);
    let scale = Vec3::new(2.0, 3.0, 4.0);
    let child = world.spawn(Entity::empty(Transform::new(Vec3::Z, rotation, scale)));

    for (parent, expected) in [
        (Some(a), Vec4::new(1.0, 0.0, 1.0, 1.0)),
        (Some(b), Vec4::new(0.0, 1.0, 1.0, 1.0)),
        (None, Vec4::new(0.0, 0.0, 1.0, 1.0)),
    ] {
        match parent {
            Some(id) => world.set_parent(child, id),
            None => world.clear_parent(child),
        }
        assert_eq!(world[child].parent, parent);
        let local = &world[child].transform;
        assert_eq!(local.position, Vec3::Z);
        assert_eq!(local.rotation, rotation);
        assert_eq!(local.scale, scale);
        assert_point_close(world.model_matrix(child) * Vec4::W, expected);
    }
}

#[test]
fn despawn_removes_only_the_selected_subtree() {
    let mut world = World::default();
    let root = spawn(&mut world);
    let branch = spawn(&mut world);
    let sibling = spawn(&mut world);
    let a = spawn(&mut world);
    let b = spawn(&mut world);
    let leaf = spawn(&mut world);
    world.set_parent(branch, root);
    world.set_parent(sibling, root);
    world.set_parent(a, branch);
    world.set_parent(b, branch);
    world.set_parent(leaf, a);

    world.despawn(branch);

    for id in [branch, a, b, leaf] {
        assert!(world.get(id).is_none(), "{id:?} survived despawn");
    }
    assert!(world.get(root).is_some());
    assert_eq!(world[sibling].parent, Some(root));
}

#[test]
fn despawn_only_promotes_direct_children_and_keeps_deeper_links() {
    let mut world = World::default();
    let root = spawn(&mut world);
    let branch = spawn(&mut world);
    let a = spawn(&mut world);
    let b = spawn(&mut world);
    let leaf = spawn(&mut world);
    world.set_parent(branch, root);
    world.set_parent(a, branch);
    world.set_parent(b, branch);
    world.set_parent(leaf, a);
    world[branch].transform.position = Vec3::X;
    world[a].transform.position = Vec3::Y;

    world.despawn_only(branch);

    assert!(world.get(branch).is_none());
    assert_eq!(world[a].parent, Some(root));
    assert_eq!(world[b].parent, Some(root));
    assert_eq!(world[leaf].parent, Some(a));
    assert_eq!(world[a].transform.position, Vec3::Y);
    assert_point_close(world.model_matrix(leaf) * Vec4::W, Vec4::Y + Vec4::W);
}

#[test]
fn despawn_only_on_root_detaches_its_children() {
    let mut world = World::default();
    let root = spawn(&mut world);
    let child = spawn(&mut world);
    world.set_parent(child, root);

    world.despawn_only(root);

    assert!(world.get(root).is_none());
    assert_eq!(world[child].parent, None);
}

#[test]
#[should_panic]
fn set_parent_rejects_self_parenting() {
    let mut world = World::default();
    let id = spawn(&mut world);
    world.set_parent(id, id);
}

#[test]
#[should_panic]
fn set_parent_rejects_an_indirect_cycle() {
    let mut world = World::default();
    let root = spawn(&mut world);
    let child = spawn(&mut world);
    let leaf = spawn(&mut world);
    world.set_parent(child, root);
    world.set_parent(leaf, child);
    world.set_parent(root, leaf);
}

#[test]
#[should_panic]
fn set_parent_rejects_a_missing_parent() {
    let mut world = World::default();
    let child = spawn(&mut world);
    world.set_parent(child, EntityID(u64::MAX));
}

#[test]
#[should_panic]
fn set_parent_rejects_a_missing_child() {
    let mut world = World::default();
    let parent = spawn(&mut world);
    world.set_parent(EntityID(u64::MAX), parent);
}
