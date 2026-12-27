//! Native comparisons for the public calculation drafts in docs/spec.

#[cfg(feature = "astro")]
#[path = "spec/astronomy.rs"]
mod astronomy;
#[path = "spec/lunar.rs"]
mod lunar;
#[path = "spec/pillars.rs"]
mod pillars;
#[path = "spec/relations.rs"]
mod relations;
#[path = "spec/time.rs"]
mod time;

fn rows(tsv: &str, prefix: char, count: usize) -> impl Iterator<Item = [&str; 7]> {
    let mut lines = tsv.lines();
    assert_eq!(
        lines.next(),
        Some("id\tinput\tpolicy\tdata\texpected\tsource\tcheck")
    );
    assert_eq!(lines.clone().count(), count, "{prefix} case count");
    lines.enumerate().map(move |(i, line)| {
        let row: [_; 7] = line.split('\t').collect::<Vec<_>>().try_into().unwrap();
        assert_eq!(row[0], format!("{prefix}{:02}", i + 1));
        row
    })
}
