use frr_gen::world::SealedWorld;

fn leak(world: &SealedWorld) {
    let _ = world.private_shippers();
}

fn main() {}
