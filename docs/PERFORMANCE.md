# 性能基线

本仓库目前没有历史性能基线。这个工具先记录 NAS 服务共同只读接口的顺序响应延迟，便于在相同机器、服务配置和请求参数下比较改动前后的结果。

## 运行

先按 [API 文档](./API.md) 启动一个 NAS 实现，再在仓库根目录运行：

```bash
python tools/benchmark_nas_api.py --url http://127.0.0.1:8080 --requests 100 --warmup 10 --output benchmark-before.json
```

默认测量存储卷、用户和 SMB 共享列表接口。可以重复 `--path` 测量自定义只读接口：

```bash
python tools/benchmark_nas_api.py --url http://127.0.0.1:8082 --path /api/push/status --requests 200 --warmup 20
```

报告包含平均值、p50、p95、p99、最小值、最大值和平均响应体大小。保存基线后，使用相同机器、服务版本、端口、预热次数和请求次数再测一次，例如输出到 `benchmark-after.json`。

## 如何解读

- 先比较 p95 和 p99；它们更容易显示偶发慢请求。
- 如果变化小于机器和网络造成的波动，增加请求次数并重复测量。
- 这个脚本顺序发出 GET 请求，不测启动时间、空闲内存、并发压力或桌面 UI 响应时间。它适合建立 NAS API 延迟基线，不能替代这些场景的专门测试。
