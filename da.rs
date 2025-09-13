fn main() -> std::io::Result<()> {
    let some: Option<i32> = Some(55);
    let result = some.map(|some| some * some);
    Ok(())
}

