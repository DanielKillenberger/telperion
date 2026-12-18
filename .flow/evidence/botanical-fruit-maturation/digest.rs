
#[cfg(test)]
#[test]
#[ignore]
fn fruit_dormant_bytes() {
    use telperion_core::{mesh, presets::{CATALOGUE, by_identity}};
    use std::{io::Write, process::{Command, Stdio}};
    for (_,id,_,_) in CATALOGUE {
        let mut f = by_identity(id).unwrap();
        f.skeleton.seed = 1;
        let mesh = mesh::drawn(&f).unwrap();
        let bytes = encode_tree_mesh(&mesh).unwrap();
        let mut sha = Command::new("sha256sum").stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
        sha.stdin.take().unwrap().write_all(&bytes).unwrap();
        let out = sha.wait_with_output().unwrap();
        assert!(out.status.success());
        println!("DIGEST {id} {} {} {}",f.age,bytes.len(),&std::str::from_utf8(&out.stdout).unwrap()[..64]);
    }
}
