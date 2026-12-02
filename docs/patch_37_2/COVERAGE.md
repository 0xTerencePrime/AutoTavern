# 37.2 覆盖账本

`coverage.jsonl` 列出已知 300 个缺失基线定义，包含 158 个新主条目、金色、英雄技能和额外衍生／回归依赖，未公开实体也保留在分母。所有路径以 `crates/taverngym/` 为前缀；函数名可直接 `rg` 定位。`scenario_passed_preview` 只表示已列场景通过，仍受 E14/E15 等证据边界约束；`partial` 不能计为完整实现；自然资格另见 pool.roots.jsonl，当前 850 可用／14 隔离；可执行候选不自动入池。

原 525 条公告差量完整名单继续在 `changes.preview.jsonl`；369 条非新公告行另列 `old.coverage.jsonl`。新旧账本分开计数；旧账本可直接找到源码、测试与原响应。部分普通重做已有场景，复用／时序审计与池轮换仍逐项保留，不能把新定义比例当作全季进度。全局共享层另外见 IMPLEMENTATION / PROGRESS，37.0.3 承接差量见 CARRYOVER。

```bash
# 当前新增主条目的状态分布
jq -s 'map(select(.role=="new_primary")) | group_by(.status) | map({status:.[0].status,count:length})' docs/patch_37_2/coverage.jsonl
# 只看已写代码与测试入口
jq -c 'select(.script!=null) | {dbf,status,script,test,evidence}' docs/patch_37_2/coverage.jsonl
# 所有待证据项（不要删除来提高覆盖率）
jq -c 'select(.status=="needs_evidence" or .status=="unpublished" or .status=="partial")' docs/patch_37_2/coverage.jsonl
```

12 代表样本的校准结果：11 个已有可执行场景，其中伊特努丝仅部分；沙漠决斗者仍因 E13 未选定触发范围。更复杂的复制、附加效果、队列和全量池交互仍会增加实耗，不能从普通效果注册速度外推全部完成时间。

E44 更新：原 300 定义名单保持不删项，金色 134534 从缺实体转为已测；额外两个新知实体 132156/132510 在 supplemental.coverage.jsonl，不能用原 300 的比例掩盖新增分母。伊特努丝虽可选仍记 partial，因部分时序是用户要求可玩后的预览约定。
