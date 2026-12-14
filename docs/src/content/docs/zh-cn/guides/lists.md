---
title: 渲染长列表
description: 渲染时借用列表数据，给可交互的行设置稳定标识。数据量较大时只构建可见行。
---

渲染时借用列表数据，给可交互的行设置稳定标识。数据量较大时只构建可见行。

## 列表里优先用引用

避免在 render 循环里做不必要的 clone：

```rust
rsx! {
    <ul>
        {for item in &self.items {
            <li>{item.name.as_str()}</li>
        }}
    </ul>
}
```

## 可交互的行

如果重复的行是可交互的，添加 `key`：

```rust
rsx! {
    <ul>
        {for item in &self.items {
            <li key={item.id} onClick={cx.listener(Self::select_item)}>
                {item.name.as_str()}
            </li>
        }}
    </ul>
}
```

## 虚拟列表

当等高列表规模可能超过几百行时，将 `{for ...}` 换为 `<uniform_list>`，让 GPUI 每帧只构建当前视口内的可见切片：

```rust
rsx! {
    <uniform_list
        id="incident-rows"
        count={self.rows.len()}
        class="flex-1 size-full"
        render={cx.processor(|view, range, _window, cx| {
            range.map(|ix| view.render_row(ix, cx)).collect()
        })}
    />
}
```

[查看原生事故队列的实现](/gpui-rsx/zh-cn/examples/incident-console/)
