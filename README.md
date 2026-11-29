# Loom

> weave your system —— 把磁盘、配置、密钥……编织成一台可用的系统。

Loom 是一个用 [ratatui](https://ratatui.rs) 写的**通用 TUI 安装器前端**：
它只负责问卷、校验、进度展示，发行版知识全部压进可插拔的**后端**里。
第一个后端是 [nixos-config](https://github.com/zhiying-326/nixos-config)
的 `installer/backend.sh`（NixOS + disko + facter），未来计划支持 Arch。

## 架构

```text
Loom（本仓库，发行版无关）
  ├─ 问卷渲染 / 即时校验 / 双语 / 密码掩码
  ├─ 进度面板 + 日志面板
  └─ 只认识"后端协议"，不认识 flake/disko/mesh

后端（各自仓库，实现同一协议）
  ├─ NixOS: nixos-config/installer/backend.sh
  └─ Arch:  未来，pacstrap 那套
```

## 后端协议（v0）

```bash
<backend> list-disks --json        # → [{path,size,model,serial}]
<backend> validate --config FILE   # → {ok, errors:[{field,msg}]}（权威校验）
<backend> install --config FILE    # 执行安装；密码只走 INSTALLER_*_PASSWORD 环境变量
```

- 配置 JSON 与 `nixos-config/installer/example-config.json` 同构（见 `src/backend.rs`）。
- **密码永不进 JSON / argv / 日志**；前端用后即 zeroize。
- 前端只做格式级校验（hostname 正则、CIDR 格式），环境判断（live 盘排除、
  age key 可读性）以后端 `validate` 为准。

## 里程碑

- [ ] **M1** 硬编码 NixOS 8 问流程，替代 gum；安装阶段交还终端给后端直跑
- [ ] **M2** JSONL 进度事件 → 步骤清单 + 日志面板
- [ ] **M3** schema 驱动问卷（后端描述问题），前端彻底发行版无关
- [ ] **M4** Arch 后端，前端零改动

## 开发

```bash
nix develop        # rustc / cargo / clippy / rustfmt / rust-analyzer
cargo run          # 运行 TUI（q / Esc 退出）
cargo test
cargo clippy --all-targets -- -D warnings
nix build          # 打包（rustPlatform + Cargo.lock）
nix fmt            # nixfmt
```

在 live ISO 上将来可以 `nix run github:zhiying-326/Loom` 直接启动。

## 状态

scaffold：终端生命周期 + 事件循环 + 协议类型已就位，问卷流程尚未实现。
nixos-config 的 gum 安装器仍是当前可用版本，Loom 对齐验证后才切换。
