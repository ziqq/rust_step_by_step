fn main() {
    let mut args = std::env::args().skip(1);
    let after = args
        .next()
        .expect("pass a cursor ID")
        .parse()
        .expect("the cursor must fit in u64");
    let limit = args
        .next()
        .expect("pass a page limit")
        .parse()
        .expect("the limit must fit in usize");
    let mut ids = Vec::new();
    for arg in args {
        ids.push(arg.parse().expect("each message ID must fit in u64"));
    }

    let page = collect_page(&ids, after, limit);
    println!("Page: {page:?}");
}

fn collect_page(ids: &[u64], after: u64, limit: usize) -> Vec<u64> {
    todo!("collect at most {limit} IDs after {after} from {ids:?}")
}
