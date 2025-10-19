use vulkan_engine::*;

fn main() {
    let hash = utils::fnv1a_64("Hello world!".as_bytes());
    let hash2 = hstr!("Hello world2!");

    println!("Hash: {hash}.");
    println!("Hash: {hash2}.");
}
