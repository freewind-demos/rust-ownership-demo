# Rust Ownership Demo

## 简介

演示 Rust 所有权系统的核心概念。

## 基本原理

Rust 的所有权系统是其最独特的特性，消除了很多语言中的常见 bug：
- 内存安全问题
- 空指针异常
- 数据竞争

### 所有权规则

1. 每个值有一个所有者
2. 同一时间只有一个所有者
3. 当所有者离开作用域，值会被丢弃

## 启动和使用

### 环境要求
- Rust 1.56+

### 运行

```bash
cargo run
```

## 教程

### 移动语义

堆上的数据（如 String）默认是移动而不是复制：

```rust
let s1 = String::from("hello");
let s2 = s1; // s1 移动到 s2
// println!("{}", s1); // 错误！s1 已无效
println!("{}", s2); // 正确
```

### Copy 类型

栈上的基本类型是 Copy 的，复制后原变量仍然有效：

```rust
let x = 5;
let y = x; // 复制
println!("x = {}, y = {}", x, y); // 两者都有效
```

### 函数中的所有权

```rust
fn takes_ownership(s: String) {
    println!("{}", s);
} // s 在这里被丢弃

let str = String::from("hello");
takes_ownership(str);
// str 已经无效
```
