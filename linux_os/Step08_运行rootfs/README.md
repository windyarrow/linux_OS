# Step 08：运行 rootfs

## 目标

使用 Debian/Alpine 最小 rootfs，在容器内运行真实的 Linux 程序。

## 原理

### rootfs 是什么

rootfs 是一个最小的 Linux 文件系统，包含：
- `/bin/bash` — Shell
- `/usr/bin/coreutils` — ls/cp/mv/rm 等工具
- `/lib/libc.so.6` — glibc
- `/etc/*` — 配置文件
- `/dev/*` — 设备文件

我们可以下载现成的 rootfs 镜像，不需要自己构建。

### 准备 rootfs

```bash
# 下载 Alpine 最小 rootfs（约 3MB）
wget https://dl-cdn.alpinelinux.org/alpine/v3.19/releases/aarch64/alpine-minirootfs-3.19.0-aarch64.tar.gz

# 解压到目录
tar -xzf alpine-minirootfs-*-aarch64.tar.gz -C rootfs/
```

### 在容器内运行程序

```bash
# chroot 到 rootfs，执行 bash
chroot rootfs /bin/sh

# 在容器内
/ $ ls
bin  dev  etc  home  lib  media  mnt  proc  root  run  sbin  sys  tmp  usr  var
/ $ cat /etc/os-release
NAME=Alpine Linux
```

### 为什么到这一步就成功了

如果前面的步骤都正确实现了：
- Linux ELF 能正确加载 ✓
- syscall 接口正确 ✓
- procfs/chroot 正确 ✓

Linux 程序会以为它运行在真正的 Linux 上，它会：
1. 调用 `open("/bin/sh", O_RDONLY)` 打开 shell
2. 调用 `read()` 从终端读取输入
3. 调用 `write()` 输出到终端
4. 调用 `exit()` 退出

所有这些都通过我们实现的 syscall 层处理。

### 验证

运行后应在 QEMU 中看到：
```
/ # ls
bin   dev  home  lib    media  opt   root  sbin  sys   usr
/etc  etc  lib   media  mnt    proc  run   srv   tmp   var
/ # echo "Hello from container!"
Hello from container!
```

### 更进一步

- 用 Debian rootfs（更大的生态，`apt install` 可以安装任意包）
- 实现 cgroups 资源限制
- 实现网络命名空间
- 优化性能
