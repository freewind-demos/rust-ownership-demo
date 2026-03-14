fn main() {
    println!("=== Rust 所有权系统演示 ===\n");

    // 1. 所有权的基本规则
    // - 每个值有一个所有者
    // - 同一时间只有一个所有者
    // - 当所有者离开作用域，值会被丢弃

    // 栈上的数据：Copy 类型（整数等基本类型）
    let x = 5;
    let y = x; // 这里复制了值，x 和 y 都有效
    println!("x = {}, y = {}", x, y);

    // 堆上的数据：非 Copy 类型
    let s1 = String::from("hello"); // s1 拥有这块堆内存
    // let s2 = s1; // 错误！s1 的所有权被移动到 s2
    // println!("{}", s1); // 编译错误！因为 s1 不再有效

    // 正确做法1：移动
    let s2 = s1; // 所有权从 s1 移动到 s2
    // println!("{}", s1); // 错误！s1 已经无效
    println!("s2 = {}", s2); // 正确

    // 正确做法2：克隆（深拷贝）
    let s3 = String::from("world");
    let s4 = s3.clone(); // 克隆会复制堆上的数据
    println!("s3 = {}, s4 = {}", s3, s4); // 两者都有效

    // 2. 函数中的所有权
    let str = String::from("ownership");
    takes_ownership(str); // str 的所有权移动到函数内
    // println!("{}", str); // 错误！str 已经无效

    let num = 42;
    makes_copy(num); // i32 是 Copy 类型，复制而不是移动
    println!("num 仍然有效: {}", num); // 正确！num 仍然有效

    // 3. 返回值转移所有权
    let s5 = String::from("give");
    let s6 = takes_and_gives_back(s5);
    // println!("{}", s5); // 错误！
    println!("s6 = {}", s6); // 正确

    println!("\n=== 总结 ===");
    println!("栈上的基本类型是 Copy 的，复制后原变量仍然有效");
    println!("堆上的数据默认是移动的，避免了双重释放的风险");
}

// 这个函数获取字符串的所有权
fn takes_ownership(s: String) {
    println!("获得了所有权: {}", s);
} // s 在这里被丢弃

// 这个函数获取 Copy 类型，不影响原变量
fn makes_copy(i: i32) {
    println!("复制了值: {}", i);
} // i 在这里被丢弃（只是栈上的副本）

// 返回值转移所有权
fn takes_and_gives_back(s: String) -> String {
    println!("获得了所有权并返回: {}", s);
    s // 所有权返回给调用者
}
