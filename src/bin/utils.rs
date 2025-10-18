use vulkan_engine::*;

fn main() {
    let hash = utils::fnv1a("Hello world!".as_bytes());
    let hash2 = utils::fnv1a("Hello world2!".as_bytes());

    println!("Hash: {hash}.");
    println!("Hash: {hash2}.");
}
