pub fn static_path() -> &'static str {
    "/static"
}

pub fn make_path(num: i32) -> String {
    let formatted_num = format!("{:0>4}", num);
    let len = formatted_num.len();

    let last_two = &formatted_num[len - 2..];
    let two_before_last = &formatted_num[len - 4..len - 2];
    let integer_part = formatted_num.parse::<i32>().unwrap();

    format!("/{}/{}/{}", two_before_last, last_two, integer_part)
}
