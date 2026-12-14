---
title: 事件与状态更新
description: 先确定状态改变后由谁调用 `cx.notify()`，避免一次操作触发两次通知。
---

先确定状态改变后由谁调用 `cx.notify()`，避免一次操作触发两次通知。

## 事件监听器

`InteractiveText` 的 `onClick` 和 `on_click` 也支持通过 tuple 传入两个参数：

```rust
rsx! {
    <div base={InteractiveText::new("text", StyledText::new("reserve"))}
        onClick={(vec![0..7], |_, _, _| {})} />
}
```

该写法展开为 `.on_click(ranges, listener)`。普通 `Div` 的监听器继续使用
单参数写法 `onClick={listener}`。

视图回调可以使用可选的 `rsx_listener!` 宏，处理器保留 GPUI 的
`(view, event, window, cx)` 四参签名：

```rust
use gpui_rsx::rsx_listener;

rsx! {
    <button onClick={rsx_listener!(cx, notify, |view, _, _, _| {
        view.count += 1;
    })}>{"Increment"}</button>
}
```

`rsx_listener!(cx, handler)` 直接调用 `cx.listener(handler)`，由处理器负责通知。
显式使用 `notify` 时，宏会在处理器正常返回后调用 `cx.notify()`，包括没有修改状态就提前
返回的情况；此时避免在处理器中再添加无条件通知。上下文和处理器表达式均只求值一次。
支持 `move` 闭包和函数表达式；回调仍是同步 `Fn`，不保证 panic 或异步任务结束时通知。
读取泛型事件字段时可能需要标注 `event: &MouseDownEvent`。
鼠标按钮仍使用原有 tuple 写法：
`onMouseDown={(MouseButton::Right, rsx_listener!(cx, notify, handler))}`。

## 显式状态更新

`rsx_update!(view, cx, update)` 接收可变视图及其匹配的 `Context<View>`，执行同步
`FnOnce` 更新，在正常返回后调用 `cx.notify()`，并返回更新结果。多项字段修改可以共用一次通知：

```rust
use gpui_rsx::{rsx_listener, rsx_update};

rsx! {
    <div onClick={rsx_listener!(cx, |view, _, _, cx| {
        rsx_update!(view, cx, |view, _| {
            view.count += 1;
            view.label = String::from("updated");
        });
    })}>{"Update"}</div>
}
```

视图、上下文和更新表达式各求值一次；支持移动值和借用捕获，无需 `'static`。
提前返回、没有字段变化时仍会通知。此处由 `rsx_update!` 负责通知，因此使用普通监听器形式。
宏不会拦截其他赋值，不提供 panic 回滚或异步完成通知；异步结果就绪后应再次显式更新实体。
实体及其生命周期仍由 GPUI 管理。

每次调用各自执行 `cx.notify()`，不会自动合并多次调用，也不会抑制更新闭包内部的通知。
