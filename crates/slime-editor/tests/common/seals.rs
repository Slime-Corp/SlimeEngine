//! The seals of a journal's entries (`Editor::keep_journal`), made again by the tests that change a
//! journal: what is written at once ends with a line `# end` and the start of its fingerprint.

/// `journal`, each of its seals made again for what it follows now, and what follows the last sealed.
pub fn resealed(journal: &str) -> String {
    let (mut all, mut one) = (String::new(), String::new());
    for line in journal.split_inclusive('\n') {
        if line.starts_with("# end ") {
            seal(&mut all, &mut one);
        } else {
            one.push_str(line);
        }
    }
    seal(&mut all, &mut one);
    all
}

/// Adds `one` to `all`, with its seal, and empties it.
fn seal(all: &mut String, one: &mut String) {
    if one.is_empty() {
        return;
    }
    let fingerprint = slime_cook::ids::fingerprint(one.as_bytes());
    all.push_str(one);
    all.push_str(&format!("# end {}\n", &fingerprint[..16]));
    one.clear();
}
