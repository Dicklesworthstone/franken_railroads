use frr_gen::world::{SealedWorld, WorldCommitment};

pub fn public_handle(world: &SealedWorld) -> WorldCommitment {
    world.commitment()
}

fn main() {}
