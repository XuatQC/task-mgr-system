# Thiết kế MongoDB — Task Manager (Đồng bộ · Dịch · Thông báo · Nhắc nhở · Settings · Xác thực)

## Nguyên tắc thiết kế áp dụng

1. **Embed** dữ liệu luôn đọc cùng nhau và có kích thước bị chặn (bounded): `task.source`, `task.mappingTrace`, `project.stats`.
2. **Reference + collection riêng** cho dữ liệu tăng vô hạn theo thời gian, cần phân trang/index độc lập: `task_events`, `sync_runs`, `dlq_items`, `translation_items`, `notifications`, `reminder_scans`. Tránh nhét mảng lịch sử vào document cha — dễ khiến document phình to, update chậm dần, có ngày chạm giới hạn 16MB của MongoDB.
3. **Denormalize để đọc nhanh** cho màn hình dashboard/list (`project.stats`, `task.projectKey`, `dlq_items.projectId`) — chấp nhận ghi nhiều nơi khi cập nhật, đổi lại đọc dashboard không cần aggregate real-time.
4. **Dedup key dùng định danh ổn định**, không dùng key nội bộ có thể đổi tên — áp dụng cho `tasks.dedupKey` (dùng `containerKey`) và `reminder_rules.scope` (dùng `projectId` chứ không dùng `project.key`).
5. **Không bao giờ lưu secret thật vào DB** — token/API key/Slack webhook URL chỉ lưu dạng tham chiếu `keychain://...`; raw JSON audit lưu ở filesystem (`$APPDATA/raw`), không lưu trong MongoDB. Vì sync/dịch chạy trên server (không chạy trên desktop client), secret thật phải nằm trong secret store **phía server** (Vault/KMS/OS keychain của chính máy chủ) — không phải OS keychain của từng máy người dùng. Cụm `keychain://...` chỉ là quy ước đặt tên cho "tham chiếu tới secret store", không quy định máy nào giữ.
6. **MongoDB không tự ràng buộc toàn vẹn tham chiếu** (không có FOREIGN KEY) — mọi quan hệ `ref` phải được đảm bảo ở application layer.
7. **Chống chạy trùng (single-fire guard)** áp dụng cho mọi tiến trình định kỳ (sync polling, reminder scan) — dùng field `lock` có `acquiredAt` để tự giải phóng khi treo quá lâu.
8. **Field trạng thái phái sinh (derived) phải có 1 quy tắc tính rõ ràng**, không để nhiều field cùng diễn tả 1 trạng thái mà không có thứ tự ưu tiên — VD `connectors.status`.
9. **Tách riêng "log để hiển thị/audit" khỏi "bản ghi để enforce ràng buộc"** khi cần chống trùng nhưng log gốc lại tăng vô hạn — áp dụng cho Reminder: `reminder_scans` (audit, bounded theo từng lượt quét) tách khỏi `reminder_sent_log` (bounded theo số lần gửi thành công, mang unique index thật để chặn anti-spam ở tầng DB).
10. **Tách riêng "dữ liệu đã lưu cho 1 entity" khỏi "cache dùng chung để tái sử dụng qua nhiều entity"** khi 2 khái niệm này có vòng đời xoá khác nhau — áp dụng cho Dịch: `translation_items` (bản dịch đã lưu cho từng task, không được xoá khi "Xoá cache") tách khỏi `translation_cache` (cache content-hash dùng chung toàn app, xoá được độc lập).
11. **Phân biệt rõ "dữ liệu tính live tại thời điểm xem" và "dữ liệu đã ghi lại từ 1 lần chạy trong quá khứ"** — 2 loại này thường KHÔNG khớp số liệu với nhau (VD "Candidate" của Reminder luôn tính live từ `tasks`, khác với `reminder_scans.decisions` chỉ ghi lại quyết định của riêng lần quét đó) — đừng lấy nhầm nguồn khi cả hai đều "trông giống nhau".
12. **Mọi thao tác "kiểm tra-rồi-ghi" phải dùng atomic operator của MongoDB**, không đọc giá trị ra rồi ghi lại ở code application — cần thiết ngay cả khi chỉ có server chạm MongoDB (client-server), vì server có thể chạy nhiều instance hoặc job scheduler bị kích hoạt trùng. Áp dụng cho: acquire `syncLock`/`reminder_scheduler.lock` (`findOneAndUpdate` với điều kiện lock nằm trong filter), tăng `dlq_items.attempts` (`$inc`), insert `reminder_sent_log` (dựa vào unique index báo lỗi trùng), và **kiểm tra + trừ ngân sách dịch** (`findOneAndUpdate` với điều kiện `usedUsdCents + chiPhíDự kiến <= monthlyCapUsdCents` ngay trong filter, tăng `usedUsdCents` bằng `$inc` cùng lúc) — nếu không atomic, 2 job dịch chạy đồng thời có thể cùng "thấy còn ngân sách" rồi cùng vượt cap.

## Danh sách 16 collections

| #   | Collection           | Nhóm chức năng                                  |
| --- | -------------------- | ----------------------------------------------- |
| 1   | `connectors`         | Đồng bộ                                         |
| 2   | `tasks`              | Đồng bộ + Dịch (dùng chung)                     |
| 3   | `task_events`        | Đồng bộ                                         |
| 4   | `sync_runs`          | Đồng bộ                                         |
| 5   | `dlq_items`          | Đồng bộ                                         |
| 6   | `translation_items`  | Dịch                                            |
| 7   | `translation_cache`  | Dịch                                            |
| 8   | `notifications`      | Thông báo                                       |
| 9   | `reminder_rules`     | Nhắc nhở                                        |
| 10  | `reminder_scheduler` | Nhắc nhở                                        |
| 11  | `reminder_scans`     | Nhắc nhở                                        |
| 12  | `reminder_sent_log`  | Nhắc nhở                                        |
| 13  | `projects`           | Dùng chung                                      |
| 14  | `members`            | Dùng chung                                      |
| 15  | `app_settings`       | Dùng chung (cấu hình toàn app, gồm cả Settings) |
| 16  | `users`              | Xác thực (Auth)                                 |

`projects` và `tasks` nên xây trước tiên vì mọi collection khác đều tham chiếu tới chúng.

---

## NHÓM ĐỒNG BỘ (Sync)

### 1. `connectors`

| Thuộc tính                      | Kiểu                                                       | Mô tả                                                                                                                                             |
| ------------------------------- | ---------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------- |
| `_id`                           | ObjectId                                                   | Khoá chính                                                                                                                                        |
| `source`                        | String enum: `backlog`\|`github`\|`notion`                 | Loại nguồn dữ liệu, quyết định logic fetch/normalize nào được dùng                                                                                |
| `name`                          | String                                                     | Tên hiển thị trên card (VD "Backlog", "GitHub")                                                                                                   |
| `status`                        | String enum: `connected`\|`syncing`\|`error`\|`disabled`   | **Derived field** — được tính lại từ `enabled` + `syncLock` + kết quả `sync_runs` gần nhất theo quy tắc bên dưới bảng                             |
| `enabled`                       | Boolean                                                    | Cờ bật/tắt do người dùng set qua switch — nguồn sự thật cho việc connector có được phép chạy sync hay không                                       |
| `credentialRef`                 | String                                                     | Chuỗi tham chiếu dạng `keychain://backlog/api-token` — tuyệt đối không chứa token thật                                                            |
| `config.spaceUrl`               | String                                                     | Bắt buộc khi `source = "backlog"`                                                                                                                 |
| `config.org` / `config.repo`    | String                                                     | Bắt buộc khi `source = "github"`. Mỗi connector GitHub gắn với đúng 1 repo                                                                        |
| `config.pollingIntervalMinutes` | Number enum: 1\|5\|15\|60                                  | Chu kỳ polling incremental                                                                                                                        |
| `config.saveRawJson`            | Boolean                                                    | Có lưu raw JSON ra file để audit/replay không                                                                                                     |
| `config.redactPii`              | Boolean                                                    | Có ẩn PII trước khi ghi raw không                                                                                                                 |
| `config.notifyOnNewTask`        | Boolean                                                    | Có sinh `notifications` (kind=`task_created`) khi phát hiện task mới không                                                                        |
| `trackedContainers`             | Array\<{containerKey: String, projectId: ObjectId\|null}\> | Danh sách container theo dõi, liên kết cứng tới `projects._id`; `projectId=null` khi chưa resolve                                                 |
| `syncLock.isLocked`             | Boolean                                                    | true khi đang có 1 tiến trình sync chạy                                                                                                           |
| `syncLock.acquiredAt`           | Date\|null                                                 | Thời điểm giữ lock; quá ngưỡng timeout thì coi là lock chết                                                                                       |
| `syncLock.runId`                | ObjectId\|null                                             | Trỏ tới `sync_runs._id` đang giữ lock                                                                                                             |
| `stats.totalTasksSynced`        | Number                                                     | Tổng số task đã đồng bộ cộng dồn                                                                                                                  |
| `stats.lastSyncAt`              | Date                                                       | Thời điểm đồng bộ gần nhất                                                                                                                        |
| `stats.watermark`               | Date                                                       | Con trỏ thời gian cho incremental sync                                                                                                            |
| `stats.availableProjectsCount`  | Number                                                     | Số project phát hiện được khi test kết nối                                                                                                        |
| `updatedBy`                     | ObjectId\|null (ref `users`)                               | Người vừa bật/tắt `enabled` hoặc sửa `config` gần nhất — null nếu do hệ thống tự set (VD `syncLock` acquire/release không tính là "sửa" bởi user) |
| `createdAt` / `updatedAt`       | Date                                                       | Audit                                                                                                                                             |

**Quy tắc tính `status`:** (1) `enabled=false` → `disabled`; (2) `enabled=true` và `syncLock.isLocked=true` → `syncing`; (3) `enabled=true`, không khoá, `sync_runs` gần nhất `result ∈ {error, partial_error}` → `error`; (4) còn lại → `connected`.

**Index:** `{source:1,"config.spaceUrl":1}` unique sparse · `{source:1,"config.org":1,"config.repo":1}` unique sparse · `{"syncLock.isLocked":1}`

### 2. `tasks`

| Thuộc tính                        | Kiểu                                                                       | Mô tả                                                                                                                      |
| --------------------------------- | -------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------- |
| `_id`                             | ObjectId                                                                   | Khoá chính                                                                                                                 |
| `projectId`                       | ObjectId (ref `projects`)                                                  | Task thuộc project nào                                                                                                     |
| `projectKey`                      | String                                                                     | Denormalized, chỉ dùng hiển thị/filter UI, không dùng trong `dedupKey`                                                     |
| `title`                           | String                                                                     | Tiêu đề task                                                                                                               |
| `description.original.lang`       | String                                                                     | Ngôn ngữ gốc — Backlog thường `"ja"`, GitHub thường `"en"`                                                                 |
| `description.original.text`       | String                                                                     | Nội dung mô tả gốc                                                                                                         |
| `description.translations.<lang>` | Object                                                                     | Cache bản dịch — nguồn sự thật thật sự nằm ở `translation_items`                                                           |
| `status`                          | String enum: `Open`\|`In Progress`\|`Review`\|`Testing`\|`Done`\|`Re-open` | Trạng thái canonical; GitHub Issues gốc chỉ có open/closed, trạng thái trung gian lấy từ field tuỳ biến GitHub Projects v2 |
| `priority`                        | String enum: `High`\|`Medium`\|`Low`\|`null`                               | Độ ưu tiên                                                                                                                 |
| `assigneeId`                      | ObjectId\|null (ref `members`)                                             | Người được gán, resolve qua identity federation                                                                            |
| `assigneeRawRef`                  | String\|null                                                               | Định danh gốc tại nguồn của assignee, giữ lại kể cả khi chưa resolve được `assigneeId`                                     |
| `dueDate`                         | Date\|null                                                                 | Hạn chót (UTC)                                                                                                             |
| `complexity`                      | `null` (cố định)                                                           | UNDERIVABLE từ GitHub, chờ Phase 4                                                                                         |
| `role`                            | `null` (cố định)                                                           | Tương tự `complexity`                                                                                                      |
| `source.type`                     | String enum: `github`\|`backlog`                                           | Nguồn dữ liệu gốc                                                                                                          |
| `source.externalId`               | String                                                                     | ID tại nguồn, VD `"issue/318"`                                                                                             |
| `source.containerKey`             | String                                                                     | Repo/project tại nguồn — giá trị ổn định                                                                                   |
| `source.externalUrl`              | String                                                                     | Link mở task gốc                                                                                                           |
| `source.revision`                 | String                                                                     | Version/revision tại nguồn                                                                                                 |
| `source.lastSyncAt`               | Date                                                                       | Lần đồng bộ gần nhất của task                                                                                              |
| `source.watermark`                | Date                                                                       | Watermark khi task được lấy về                                                                                             |
| `mappingTrace`                    | Array\<{field, rawValue, canonicalValue}\>                                 | Snapshot mới nhất của việc map raw→canonical, không phải lịch sử                                                           |
| `dedupKey`                        | String, **unique index**                                                   | `"source:containerKey:externalId"`                                                                                         |
| `createdAt` / `updatedAt`         | Date                                                                       | Audit                                                                                                                      |

**Index:** `{dedupKey:1}` unique · `{projectId:1,status:1}` · `{dueDate:1}` partial · `{assigneeId:1}` · `{title:"text"}`

### 3. `task_events`

| Thuộc tính         | Kiểu                                                                                     | Mô tả                                                                                                                                                                                                                                                                               |
| ------------------ | ---------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `_id`              | ObjectId                                                                                 | Khoá chính                                                                                                                                                                                                                                                                          |
| `taskId`           | ObjectId (ref `tasks`)                                                                   | Sự kiện thuộc task nào                                                                                                                                                                                                                                                              |
| `projectId`        | ObjectId                                                                                 | Denormalized cho feed Recent Updates                                                                                                                                                                                                                                                |
| `type`             | String enum: `created`\|`status_change`\|`assignee_change`\|`due_date_change`\|`comment` | Loại sự kiện — mỗi loại có shape `payload` khác nhau                                                                                                                                                                                                                                |
| `actorId`          | ObjectId\|null (ref `members`)                                                           | Người thực hiện tại nguồn (Backlog/GitHub); null nếu do hệ thống                                                                                                                                                                                                                    |
| `payload`          | Object, shape tuỳ `type`                                                                 | `status_change`/`assignee_change`/`due_date_change`: `{from,to}`; `created`: `{}`; `comment`: `{text, externalCommentId}`                                                                                                                                                           |
| `syncMethod`       | String enum: `incremental`\|`initial`\|`manual`                                          | Loại sync sinh ra sự kiện                                                                                                                                                                                                                                                           |
| `externalEventRef` | String\|null                                                                             | ID sự kiện gốc tại nguồn — khoá idempotent **khi nguồn có event feed thật** (VD GitHub timeline event). **Null với nguồn chỉ hỗ trợ polling-diff** (Backlog: REST API polling incremental — không có event ID gốc, hệ thống tự phát hiện thay đổi bằng cách so sánh 2 lần snapshot) |
| `occurredAt`       | Date                                                                                     | Thời điểm xảy ra tại nguồn                                                                                                                                                                                                                                                          |
| `recordedAt`       | Date                                                                                     | Thời điểm hệ thống ghi nhận                                                                                                                                                                                                                                                         |

**Idempotency cho event dạng diff (không có `externalEventRef`):** dựa vào so sánh `tasks.source.revision` trước khi ghi — nếu revision không đổi so với lần sync trước thì không tạo `task_event` mới, tránh sinh trùng event khi poll lại dữ liệu chưa thay đổi.

**Index:** `{taskId:1,occurredAt:-1}` · `{projectId:1,occurredAt:-1}` · `{externalEventRef:1}` unique sparse

### 4. `sync_runs`

| Thuộc tính                    | Kiểu                                             | Mô tả                                              |
| ----------------------------- | ------------------------------------------------ | -------------------------------------------------- |
| `_id`                         | ObjectId                                         | Khoá chính                                         |
| `connectorId`                 | ObjectId (ref `connectors`)                      | Lần chạy thuộc connector nào                       |
| `source`                      | String                                           | Denormalized                                       |
| `type`                        | String enum: `initial`\|`incremental`            | Loại lần chạy                                      |
| `startedAt` / `finishedAt`    | Date                                             | Thời điểm bắt đầu/kết thúc                         |
| `durationMs`                  | Number                                           | Thời lượng chạy (ms)                               |
| `created`/`updated`/`skipped` | Number                                           | Số task tạo mới/cập nhật/bỏ qua                    |
| `result`                      | String enum: `success`\|`partial_error`\|`error` | Kết quả tổng thể, dùng để tính `connectors.status` |
| `retryCount`                  | Number                                           | Số lần retry trong lần chạy                        |

**Index:** `{connectorId:1,startedAt:-1}` · **Retention:** TTL 6-12 tháng (đã cài trong `init-db.js`, mặc định 180 ngày)

### 5. `dlq_items`

| Thuộc tính                       | Kiểu                                           | Mô tả                                                                                                                                                                                                                                        |
| -------------------------------- | ---------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `_id`                            | ObjectId                                       | Khoá chính                                                                                                                                                                                                                                   |
| `connectorId`                    | ObjectId (ref `connectors`)                    | Lỗi từ connector nào                                                                                                                                                                                                                         |
| `projectId`                      | ObjectId\|null                                 | Denormalized, resolve từ `externalRef`/`containerKey` qua `connectors.trackedContainers` tại thời điểm ghi lỗi — tránh phải lookup lại mỗi lần hiển thị lỗi kèm tên project (VD notification `sync_error` cần hiển thị "Core Platform" ngay) |
| `syncRunId`                      | ObjectId\|null (ref `sync_runs`)               | Lần chạy sync nào đã sinh ra lỗi này — phục vụ trace/debug khi nhiều lỗi phát sinh cùng lúc trong 1 run cụ thể                                                                                                                               |
| `source`                         | String                                         | Denormalized                                                                                                                                                                                                                                 |
| `externalRef`                    | String                                         | Tham chiếu bản ghi lỗi tại nguồn, VD `"saishunkan/core#291"`                                                                                                                                                                                 |
| `stage`                          | String enum: `fetch`\|`normalize`              | Bước xảy ra lỗi                                                                                                                                                                                                                              |
| `errorType` / `errorMessage`     | String                                         | Loại lỗi / thông điệp chi tiết                                                                                                                                                                                                               |
| `attempts`                       | Number                                         | Upsert tăng dần trên cùng document, không insert mới mỗi lần fail                                                                                                                                                                            |
| `firstFailedAt` / `lastFailedAt` | Date                                           | Lần đầu/gần nhất thất bại                                                                                                                                                                                                                    |
| `status`                         | String enum: `pending`\|`retrying`\|`resolved` | Chuyển trạng thái do action layer set khi user bấm "Thử lại" hoặc retry thành công                                                                                                                                                           |

**Index:** `{connectorId:1,externalRef:1,stage:1}` unique · `{status:1}` · `{projectId:1}` sparse · `{syncRunId:1}` sparse

---

## NHÓM DỊCH (Translation)

### 6. `translation_items`

| Thuộc tính          | Kiểu                                              | Mô tả                                                                                                                                                       |
| ------------------- | ------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `_id`               | ObjectId                                          | Khoá chính                                                                                                                                                  |
| `taskId`            | ObjectId (ref `tasks`)                            | Bản dịch thuộc field của task nào                                                                                                                           |
| `projectId`         | ObjectId                                          | Denormalized                                                                                                                                                |
| `field`             | String enum: `title`\|`description`               | Field đang được dịch                                                                                                                                        |
| `sourceLang`        | String                                            | Lấy theo `tasks.description.original.lang`, không hardcode                                                                                                  |
| `targetLang`        | String                                            | VD `"vi"`                                                                                                                                                   |
| `sourceText`        | String                                            | Nội dung gốc tại lần dịch gần nhất                                                                                                                          |
| `sourceContentHash` | String                                            | Hash để so khớp — khi thay đổi thì trigger dịch lại (xem luồng bên dưới). Đồng thời dùng để tra `translation_cache` chung, xem collection #7                |
| `targetText`        | String\|null                                      | Bản dịch — **đã lưu cho riêng task này**, không bị "Xoá cache dịch" ở Settings đụng vào (khác `translation_cache`)                                          |
| `status`            | String enum: `pending`\|`done`\|`edited`\|`cache` | `pending`=chờ dịch, `done`=đã dịch bởi AI (gọi API), `edited`=người dùng đã sửa tay, `cache`=lấy từ `translation_cache` do trùng hash, không tốn phí gọi AI |
| `editedByUserId`    | ObjectId\|null (ref `users`)                      | Người thật sự đã sửa tay bản dịch — null nếu chưa từng bị sửa tay (mọi bản dịch đều do AI/cache). Job dịch tự động phải bỏ qua khi field này khác null      |
| `sourceStale`       | Boolean                                           | true khi nguồn đổi nhưng không ghi đè do `editedByUserId != null`                                                                                           |
| `translatedBy`      | String\|null                                      | Provider dịch                                                                                                                                               |
| `translatedAt`      | Date\|null                                        | Thời điểm dịch xong                                                                                                                                         |
| `updatedAt`         | Date                                              | Lần sửa gần nhất                                                                                                                                            |

**Luồng khi nội dung gốc đổi:** hash không đổi → bỏ qua; hash đổi & `editedByUserId=null` → cập nhật + đặt `pending`; hash đổi & `editedByUserId != null` → giữ nguyên, chỉ đặt `sourceStale=true`.

**Index:** `{taskId:1,field:1}` unique · `{sourceContentHash:1}` · `{status:1,projectId:1}`

### 7. `translation_cache`

> Tách khỏi `translation_items` vì settings.html có nút **"Xoá cache dịch"** với mô tả _"Xoá content-hash cache (**giữ bản dịch đã lưu**)"_. Nếu cache nằm chung trong `translation_items` thì xoá cache sẽ xoá luôn bản dịch đã lưu của task — sai với hành vi mock mô tả. Cache là 1 collection **dùng chung toàn app**, độc lập với bản dịch đã gắn vào từng task.

| Thuộc tính    | Kiểu     | Mô tả                                                                             |
| ------------- | -------- | --------------------------------------------------------------------------------- |
| `_id`         | ObjectId | Khoá chính                                                                        |
| `contentHash` | String   | Hash của nội dung gốc (cùng thuật toán với `translation_items.sourceContentHash`) |
| `targetLang`  | String   | Ngôn ngữ đích, VD `"vi"`                                                          |
| `targetText`  | String   | Bản dịch dùng để tái sử dụng khi có task khác chứa nội dung gốc trùng hash        |
| `createdAt`   | Date     | Thời điểm cache được tạo                                                          |

**Cách dùng:** khi cần dịch 1 field, tra `translation_cache` theo `{contentHash, targetLang}` trước; nếu có → copy sang `translation_items.targetText`, đặt `status="cache"`, không gọi AI. Nếu không có → gọi AI, ghi kết quả vào **cả 2 nơi**: `translation_items` (bản ghi của riêng task) và `translation_cache` (để task khác sau này tái sử dụng).

**"Xoá cache dịch" (Settings) = xoá toàn bộ `translation_cache`**, hoàn toàn không đụng tới `translation_items` — khớp đúng mô tả "giữ bản dịch đã lưu" trong mock.

**Index:** `{contentHash:1,targetLang:1}` unique

---

## NHÓM THÔNG BÁO (Notifications)

### 8. `notifications`

| Thuộc tính      | Kiểu                                                                            | Mô tả                                                                                                                                 |
| --------------- | ------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------- |
| `_id`           | ObjectId                                                                        | Khoá chính                                                                                                                            |
| `kind`          | String enum: `task_created`\|`assign`\|`comment`\|`status_change`\|`sync_error` | Loại thông báo, quyết định icon + text render                                                                                         |
| `sourceEventId` | ObjectId\|null (ref `task_events`)                                              | `task_event` đã sinh ra thông báo này — khoá idempotent, mỗi task_event chỉ sinh đúng 1 notification                                  |
| `dlqItemId`     | ObjectId\|null (ref `dlq_items`)                                                | Bản ghi lỗi đã sinh ra thông báo này (chỉ với `kind=sync_error`)                                                                      |
| `read`          | Boolean                                                                         | Đã đọc hay chưa                                                                                                                       |
| `actorId`       | ObjectId\|null (ref `members`)                                                  | Người gây ra sự kiện; null nếu do hệ thống/sync                                                                                       |
| `projectId`     | ObjectId\|null                                                                  | Project liên quan — với `kind=sync_error`, lấy từ `dlqItem.projectId` (đã denormalized sẵn ở collection #5, không cần tự resolve lại) |
| `taskId`        | ObjectId\|null                                                                  | Task liên quan; null với `sync_error`                                                                                                 |
| `title`         | String                                                                          | Text đã render sẵn tại thời điểm tạo — cố tình đóng băng nội dung, không cập nhật lại sau đó                                          |
| `linkTo`        | String                                                                          | Route đích khi click, VD `"task-detail"` hoặc `"connectors"`                                                                          |
| `createdAt`     | Date                                                                            | Thời điểm tạo                                                                                                                         |

**Index:** `{sourceEventId:1}` unique sparse · `{dlqItemId:1}` unique sparse · `{read:1,createdAt:-1}` · `{kind:1,createdAt:-1}`

**Retention:** cân nhắc TTL/archive cho notification đã đọc quá N ngày.

---

## NHÓM NHẮC NHỞ (Reminder)

> Reminder cần 4 collection vì 3 mối quan tâm khác nhau không nên gộp chung: **cấu hình rule** (gần như tĩnh), **trạng thái scheduler** (runtime), **log hiển thị/audit theo lượt quét** (bounded), và **ràng buộc chống spam thật sự** (cần unique index ở tầng DB).
>
> **Lưu ý quan trọng về "Candidate" trên UI:** danh sách "Candidate" (reminder.html) là kết quả **truy vấn trực tiếp `tasks`** theo điều kiện từng rule tại thời điểm mở màn hình (VD: task nào đang overdue ngay bây giờ) — **KHÔNG phải** đọc từ `reminder_scans.decisions`. Bằng chứng: mock có 5 candidate nhưng "Lịch sử gửi" chỉ có 4 dòng quyết định — hai con số này được phép lệch nhau vì candidate có thể xuất hiện sau lần quét gần nhất. Đừng lấy nhầm nguồn dữ liệu cho 2 khu vực UI này.

### 9. `reminder_rules`

| Thuộc tính                  | Kiểu                                                                              | Mô tả                                                                                    |
| --------------------------- | --------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------- |
| `_id`                       | ObjectId                                                                          | Khoá chính                                                                               |
| `type`                      | String enum: `near_deadline`\|`overdue`\|`no_update`\|`waiting_reply`, **unique** | Chỉ có đúng 4 document cố định                                                           |
| `enabled`                   | Boolean                                                                           | Bật/tắt qua switch trên UI                                                               |
| `phase`                     | Number: 1\|2                                                                      | `waiting_reply` = phase 2 → khoá không cho `enabled=true` cho tới khi app hỗ trợ Phase 2 |
| `config.thresholdHours`     | Number\|null                                                                      | (near_deadline) Ngưỡng giờ làm việc trước hạn, VD 24                                     |
| `config.repeatIntervalDays` | Number\|null                                                                      | (overdue) Chu kỳ lặp lại nhắc, VD 1 ngày                                                 |
| `config.thresholdDays`      | Number\|null                                                                      | (no_update) Ngưỡng ngày làm việc không cập nhật, VD 3                                    |
| `scope.allProjects`         | Boolean                                                                           | true = áp dụng mọi project                                                               |
| `scope.projectIds`          | Array\<ObjectId\> (ref `projects`)                                                | Project áp dụng khi `allProjects=false` — dùng `_id`, không dùng `key`                   |
| `updatedBy`                 | ObjectId\|null (ref `users`)                                                      | Người vừa bật/tắt hoặc đổi `config`/`scope` gần nhất                                     |
| `updatedAt`                 | Date                                                                              | Audit                                                                                    |

**Index:** `{type:1}` unique. 4 document (`near_deadline`/`overdue`/`no_update`/`waiting_reply`) được seed sẵn qua `init-db.js`.

### 10. `reminder_scheduler` (document đơn — `_id: "singleton"`)

| Thuộc tính                   | Kiểu                  | Mô tả                                                                                                      |
| ---------------------------- | --------------------- | ---------------------------------------------------------------------------------------------------------- |
| `scanIntervalMinutes`        | Number                | Chu kỳ quét candidate, VD 15 phút                                                                          |
| `lock.isLocked`              | Boolean               | true khi có 1 lượt quét đang chạy — single-fire guard                                                      |
| `lock.acquiredAt`            | Date\|null            | Thời điểm giữ lock, tự giải phóng nếu treo quá lâu                                                         |
| `lastScanAt`                 | Date                  | Thời điểm quét gần nhất; `nextScanAt` không lưu, tính = `lastScanAt + scanIntervalMinutes`                 |
| `todayStats.statDate`        | String `"YYYY-MM-DD"` | Ngày áp dụng các counter bên dưới; qua ngày mới thì reset về 0                                             |
| `todayStats.sent`            | Number                | Cộng dồn ngay sau mỗi lượt quét — phục vụ card "Hôm nay" mà không cần aggregate qua nhiều `reminder_scans` |
| `todayStats.skippedAntiSpam` | Number                | Tương tự                                                                                                   |
| `todayStats.skippedTerminal` | Number                | Tương tự                                                                                                   |
| `todayStats.errors`          | Number                | Tương tự                                                                                                   |

### 11. `reminder_scans` (1 document / lượt quét — audit + hiển thị lịch sử, KHÔNG dùng cho "Candidate")

| Thuộc tính              | Kiểu                                                                         | Mô tả                                                                                                    |
| ----------------------- | ---------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------- |
| `_id`                   | ObjectId                                                                     | Khoá chính                                                                                               |
| `scannedAt`             | Date                                                                         | Thời điểm quét                                                                                           |
| `candidatesEvaluated`   | Number                                                                       | Số candidate được xét trong lượt này                                                                     |
| `decisions`             | Array\<{taskId, ruleType, action: `sent`\|`skipped`, skipReason, channels}\> | Snapshot bounded theo lượt quét — phục vụ tab "Lịch sử gửi" (chỉ lịch sử, không phải candidate hiện tại) |
| `stats.sent`            | Number                                                                       | Số gửi thành công trong lượt quét này                                                                    |
| `stats.skippedAntiSpam` | Number                                                                       | Số bỏ qua do đã nhắc trong ngày                                                                          |
| `stats.skippedTerminal` | Number                                                                       | Số bỏ qua do task ở trạng thái terminal                                                                  |
| `stats.errors`          | Number                                                                       | Số lỗi khi gửi                                                                                           |

**Index:** `{scannedAt:-1}`. **Retention:** TTL/prune sau N ngày (đã cài trong `init-db.js`, mặc định 90 ngày).

### 12. `reminder_sent_log` (chỉ ghi khi gửi THÀNH CÔNG — nơi thật sự enforce anti-spam)

| Thuộc tính   | Kiểu                                                 | Mô tả                                                                           |
| ------------ | ---------------------------------------------------- | ------------------------------------------------------------------------------- |
| `_id`        | ObjectId                                             | Khoá chính                                                                      |
| `taskId`     | ObjectId (ref `tasks`)                               | Task đã được nhắc                                                               |
| `ruleType`   | String enum: `near_deadline`\|`overdue`\|`no_update` | Rule đã kích hoạt việc gửi                                                      |
| `dateBucket` | String `"YYYY-MM-DD"`                                | Ngày áp dụng anti-spam, theo working calendar timezone của app                  |
| `channels`   | Array\<`os_notification`\|`slack`\>                  | Đã gửi tới những kênh nào — gửi đồng thời nhiều kênh tính là 1 sự kiện duy nhất |
| `sentAt`     | Date                                                 | Thời điểm gửi                                                                   |

**Index:** `{taskId:1,ruleType:1,dateBucket:1}` **unique** — ràng buộc DB-level thực thi anti-spam.

---

## BẢNG DÙNG CHUNG (Shared)

### 13. `projects`

| Thuộc tính                                                                  | Kiểu                                         | Mô tả                                                                                                                                                                                                            |
| --------------------------------------------------------------------------- | -------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `_id`                                                                       | ObjectId                                     | Khoá chính                                                                                                                                                                                                       |
| `key`                                                                       | String, **unique**                           | Mã project ngắn, VD `CORE`, `MOB`, `TOOL`                                                                                                                                                                        |
| `name`                                                                      | String                                       | Tên hiển thị                                                                                                                                                                                                     |
| `timezone`                                                                  | String                                       | Timezone IANA riêng của project                                                                                                                                                                                  |
| `sources`                                                                   | Array\<{connectorId, source, containerKey}\> | Danh sách nguồn map vào project — MVP mỗi project chỉ 1 nguồn, mảng là dự phòng cho tương lai                                                                                                                    |
| `memberIds`                                                                 | Array\<ObjectId\> (ref `members`)            | Tự động thêm khi `tasks.assigneeId`/`task_events.actorId` xuất hiện lần đầu trong project                                                                                                                        |
| `settings.translationEnabled`                                               | Boolean                                      | Bật/tắt dịch cho project                                                                                                                                                                                         |
| `settings.reminderEnabled`                                                  | Boolean                                      | Bật/tắt reminder cho project                                                                                                                                                                                     |
| `settings.reminderChannelOverride`                                          | String\|null                                 | Tên Slack channel riêng cho project này (VD `"#proj-a-alerts"`), ghi đè `app_settings.channels.defaultChannel` (VD `"#proj-alerts"`) khi gửi reminder cho task thuộc project này — null = dùng mặc định toàn app |
| `stats.totalOpen` / `overdue` / `dueToday` / `doneLast7d` / `closedPercent` | Number                                       | Số liệu denormalized cho dashboard                                                                                                                                                                               |
| `stats.byStatus`                                                            | Object                                       | Đếm task theo status                                                                                                                                                                                             |
| `createdAt` / `updatedAt`                                                   | Date                                         | Audit                                                                                                                                                                                                            |

**Index:** `{key:1}` unique

### 14. `members`

| Thuộc tính                | Kiểu                                    | Mô tả                                                                                      |
| ------------------------- | --------------------------------------- | ------------------------------------------------------------------------------------------ |
| `_id`                     | ObjectId                                | Khoá chính                                                                                 |
| `displayName`             | String                                  | Tên hiển thị                                                                               |
| `identities.github`       | String\|null                            | ID định danh trên GitHub                                                                   |
| `identities.backlog`      | String\|null                            | ID định danh trên Backlog                                                                  |
| `matchStatus`             | String enum: `confirmed`\|`unconfirmed` | `confirmed` nếu match duy nhất, `unconfirmed` nếu chỉ đoán qua tên (cần xác nhận thủ công) |
| `avatarColor`             | String                                  | Màu avatar                                                                                 |
| `createdAt` / `updatedAt` | Date                                    | Audit                                                                                      |

**Index:** `{"identities.github":1}` unique sparse · `{"identities.backlog":1}` unique sparse

### 15. `app_settings` (document đơn — `_id: "singleton"`)

| Thuộc tính                            | Kiểu                                      | Mô tả                                                                                                                                                 |
| ------------------------------------- | ----------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------- |
| `general.language`                    | String                                    | Ngôn ngữ giao diện                                                                                                                                    |
| `general.theme`                       | String enum: `system`\|`light`\|`dark`    | Giao diện sáng/tối                                                                                                                                    |
| `general.defaultTimezone`             | String                                    | Timezone mặc định khi project chưa đặt riêng                                                                                                          |
| `startup.autostart`                   | Boolean                                   | Cùng khởi động hệ điều hành — cần thiết để Reminder/Sync chạy nền                                                                                     |
| `startup.minimizeToTray`              | Boolean                                   | Đóng cửa sổ = chạy nền thay vì thoát app                                                                                                              |
| `aiProvider.provider`                 | String enum: `claude`\|`openai`\|`ollama` | Provider dùng để dịch                                                                                                                                 |
| `aiProvider.model`                    | String                                    | Model cụ thể, VD `"claude-opus-4-8"`                                                                                                                  |
| `aiProvider.apiKeyRef`                | String                                    | Tham chiếu keychain                                                                                                                                   |
| `aiProvider.noTrainDpa`               | Boolean                                   | Điều khoản không dùng dữ liệu huấn luyện                                                                                                              |
| `aiProvider.redactPii`                | Boolean                                   | Ẩn PII trước khi gửi prompt dịch                                                                                                                      |
| `budget.monthlyCapUsdCents`           | Number (Integer)                          | Ngân sách dịch tối đa/tháng, lưu cents để tránh sai số làm tròn                                                                                       |
| `budget.usedUsdCents`                 | Number (Integer)                          | Đã dùng trong tháng, cents                                                                                                                            |
| `budget.resetMonth`                   | String                                    | Tháng áp dụng, format `"YYYY-MM"`                                                                                                                     |
| `workingCalendar.workHours.start/end` | String                                    | Giờ làm việc — dùng tính business-day cho Reminder                                                                                                    |
| `workingCalendar.holidayCalendars.jp` | Boolean                                   | Bỏ lịch nghỉ Nhật Bản                                                                                                                                 |
| `workingCalendar.holidayCalendars.vn` | Boolean                                   | Bỏ lịch nghỉ Việt Nam                                                                                                                                 |
| `workingCalendar.updateFrequency`     | String enum: `manual`\|`yearly`           | Tần suất refresh danh sách ngày nghỉ                                                                                                                  |
| `channels.osNotification`             | Boolean                                   | Bật kênh OS Notification                                                                                                                              |
| `channels.slackWebhookRef`            | String                                    | Tham chiếu keychain cho Slack Webhook URL — coi là secret                                                                                             |
| `channels.defaultChannel`             | String                                    | Tên channel Slack **mặc định toàn app** (VD `"#proj-alerts"`) — có thể bị override theo từng project, xem `projects.settings.reminderChannelOverride` |
| `about.autoUpdate`                    | Boolean                                   | Tự động tải & cài bản cập nhật khi khởi động                                                                                                          |
| `updatedBy`                           | ObjectId\|null (ref `users`)              | Người vừa sửa `app_settings` gần nhất — bắt buộc phải là `role="admin"` ở tầng application (xem NHÓM XÁC THỰC)                                        |
| `updatedAt`                           | Date                                      | Audit                                                                                                                                                 |

**Lưu ý — không mô hình hoá thành field lưu trữ:** phiên bản app đọc từ build metadata; dung lượng đĩa (DB path/size, raw JSON path/size) tính trực tiếp từ filesystem tại thời điểm mở màn hình, không lưu sẵn trong DB.

---

## NHÓM XÁC THỰC (Auth)

> Cần thiết vì mô hình triển khai là **client-server** — server phải biết "ai đang gọi API" để gán đúng `actorId`/`editedByUserId`/`updatedBy` ở các collection khác và để phân quyền cơ bản (VD ai được sửa `app_settings`/`reminder_rules`/`connectors`). Xác thực bằng **federation qua chính API key/Personal Access Token (PAT) của Backlog/GitHub mà người dùng đã có sẵn** — không tự xây hệ thống mật khẩu riêng, không lưu PAT thật vào DB.

### 16. `users`

| Thuộc tính                               | Kiểu                           | Mô tả                                                                                                                                                  |
| ---------------------------------------- | ------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `_id`                                    | ObjectId                       | Khoá chính                                                                                                                                             |
| `displayName`                            | String                         | Tên hiển thị, lấy từ profile trả về khi verify PAT lúc đăng nhập                                                                                       |
| `memberId`                               | ObjectId\|null (ref `members`) | Liên kết tới `members` nếu người này cũng xuất hiện như assignee/actor trong task đồng bộ — resolve qua trùng `identities.github`/`identities.backlog` |
| `identities.github`                      | String\|null                   | GitHub login đã verify (gọi `GET /user` bằng PAT lúc đăng nhập — không lưu PAT)                                                                        |
| `identities.backlog`                     | String\|null                   | Backlog user id đã verify (gọi `GET /api/v2/users/myself` bằng API key lúc đăng nhập — không lưu API key)                                              |
| `role`                                   | String enum: `admin`\|`member` | Phân quyền cơ bản — `admin` sửa được `app_settings`/`reminder_rules`/`connectors`, `member` chỉ thao tác task/dịch                                     |
| `session.tokenHash`                      | String\|null                   | Hash (không phải plaintext) của session token do **server tự cấp** sau khi verify PAT thành công — client dùng token này cho các request sau           |
| `session.issuedAt` / `session.expiresAt` | Date\|null                     | Thời điểm cấp / hết hạn session hiện tại                                                                                                               |
| `lastLoginAt`                            | Date\|null                     | Lần đăng nhập gần nhất                                                                                                                                 |
| `createdAt` / `updatedAt`                | Date                           | Audit                                                                                                                                                  |

**Luồng đăng nhập:** client gửi PAT/API key → server gọi 1 lần API "whoami" của chính Backlog/GitHub để verify danh tính → khớp với `identities.github`/`identities.backlog` đã lưu (tạo mới `users` nếu lần đầu) → server tự sinh session token, chỉ lưu **hash** vào `session.tokenHash`, trả token gốc về client → các request sau xác thực bằng token này, không cần gửi lại PAT mỗi lần.

**Liên kết với `members`:** `users.identities.*` được xác minh trực tiếp qua API Backlog/GitHub (đáng tin hơn suy đoán theo tên) — khi resolve `memberId` trùng khớp lần đầu, nên đồng thời cập nhật `members.matchStatus = "confirmed"` cho member đó, tận dụng lần đăng nhập thật để "xác nhận hộ" các match trước đó chỉ đoán qua tên.

**Vì sao không tách riêng collection `refresh_tokens`:** mỗi `users` chỉ giữ **1 session hiện hành** — đăng nhập lại (kể cả từ thiết bị khác) sẽ ghi đè `session`, tức là tự động đăng xuất phiên cũ. Đủ cho quy mô hiện tại; nếu sau này cần nhiều thiết bị/nhiều session còn hiệu lực cùng lúc thì mới cần tách `sessions` thành collection riêng.

**Index:** `{"identities.github":1}` unique sparse · `{"identities.backlog":1}` unique sparse · `{"session.tokenHash":1}` unique sparse

---

## Access pattern → collection nào phục vụ màn nào

| Màn hình      | Query chính                                                                                                                                                                      |
| ------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Dashboard     | `projects`                                                                                                                                                                       |
| Project Home  | `task_events` (Recent Updates) · `tasks` (Tasks list) · `projects` (widget Status/Sync/Cần chú ý)                                                                                |
| Task Detail   | `tasks` + `task_events` + `members`                                                                                                                                              |
| Connectors    | `connectors` + `sync_runs` + `dlq_items`                                                                                                                                         |
| Translation   | `translation_items` filter `status`/`projectId`; `translation_cache` chỉ dùng nội bộ khi dịch, không hiển thị trực tiếp                                                          |
| Notifications | `notifications` sort `createdAt`, filter `kind`/`read`                                                                                                                           |
| Reminders     | `reminder_rules` (cấu hình) + `reminder_scheduler` (trạng thái + Hôm nay) + `reminder_scans` (Lịch sử gửi) + **truy vấn live `tasks`** (Candidate — KHÔNG phải `reminder_scans`) |
| Settings      | `app_settings` + disk info đọc trực tiếp filesystem                                                                                                                              |
| Đăng nhập     | `users` — verify PAT qua API Backlog/GitHub, resolve/tạo `users`, cấp `session.tokenHash`; các request sau xác thực bằng token này để lấy `actorId`                              |

## Rủi ro & khuyến nghị vận hành

1. **Dual-write giữa `translation_items` và `tasks.description.translations`.** Ghi `translation_items` trước, cập nhật cache trên `tasks` trong cùng 1 write path; cân nhắc MongoDB transaction nếu cần đảm bảo tuyệt đối (khả dụng vì kiến trúc client-server dùng 1 cụm MongoDB dạng Atlas/replica set — xem nguyên tắc #5, #12).
2. **Dual-write giữa `translation_items` và `translation_cache`** khi dịch mới: ghi cả 2 trong cùng 1 write path, lệch nhau chỉ ảnh hưởng hiệu quả cache, không ảnh hưởng tính đúng đắn của bản dịch đã lưu.
3. **Dual-write giữa `reminder_scheduler.todayStats` và `reminder_scans.stats`** — cùng 1 con số lưu 2 nơi (nơi 1 để đọc nhanh O(1), nơi 2 để giữ chi tiết từng lượt quét). Phải cập nhật cả 2 trong cùng 1 write path ngay sau mỗi lượt quét; nếu lệch, `reminder_scans` (tổng hợp lại) luôn là nguồn đúng để đối soát.
4. **Retention cho collection tăng vô hạn:** `task_events`, `sync_runs`, `dlq_items` (đã resolved), `notifications` (đã đọc), `reminder_scans`.
5. **Lock timeout** cho `connectors.syncLock` và `reminder_scheduler.lock` — bắt buộc dùng `findOneAndUpdate` atomic để acquire (xem nguyên tắc #12), không chỉ đọc-rồi-ghi.
6. **`$jsonSchema` validator** — đã viết đầy đủ cho cả 16 collection, xem [`init-db.js`](init-db.js) (chạy qua `mongosh`, idempotent, kèm index và seed dữ liệu mặc định). Ràng buộc điều kiện theo `source` ở `connectors.config` dùng `anyOf` vì MongoDB không hỗ trợ `if/then/else`.
7. **`schemaVersion`** (optional) cho các document lớn, hữu ích khi cần migrate dần schema sau này.
8. **Field trạng thái phái sinh (derived)** — `connectors.status`, `reminder_scheduler` (không lưu `nextScanAt`) — luôn tính lại từ 1 hàm duy nhất.
9. **Anti-spam của Reminder enforce ở tầng DB** (`reminder_sent_log` unique index), không chỉ dựa vào code — vẫn cần dù chỉ server chạy scan, phòng trường hợp scheduler bị trigger trùng hoặc server chạy nhiều instance.
10. **Đừng nhầm "Candidate" (live query) với `reminder_scans.decisions` (lịch sử đã xảy ra)** — xem nguyên tắc #11 và ghi chú đầu mục Reminder.
11. **Authentication/session thiết kế ở collection `users`** (xem NHÓM XÁC THỰC) — federation qua PAT Backlog/GitHub sẵn có, không tự lưu mật khẩu. Server xác thực request bằng `session.tokenHash`, gán `actorId`/`editedByUserId`/`updatedBy` bằng `users._id` (hoặc `users.memberId` khi cần khớp với `task_events.actorId` vốn ref `members`). Giới hạn hiện tại: mỗi user chỉ 1 session tại 1 thời điểm — nếu cần đăng nhập đồng thời nhiều thiết bị thì tách `sessions` thành collection riêng.
12. **Secret (`credentialRef`/`apiKeyRef`/`slackWebhookRef`) phải nằm trong secret store phía server**, không phải OS keychain của từng máy người dùng — xem nguyên tắc #5.
13. **`updatedBy` ở `connectors`/`reminder_rules`/`app_settings` chỉ có tác dụng nếu application layer thực sự enforce `users.role="admin"` trước khi cho ghi** — MongoDB không có RBAC theo field/document, việc chặn `role="member"` sửa các collection này hoàn toàn nằm ở tầng server, không ở tầng DB.

## Ghi chú quan trọng

- Raw JSON audit lưu **file hệ thống** (`$APPDATA/raw`), không lưu trong MongoDB.
- Token/API key/Slack webhook URL không bao giờ lưu trong DB, chỉ lưu reference `keychain://...`.
- Triển khai theo thứ tự khuyến nghị: `projects` → `tasks`/`members` → `connectors`/`task_events`/`sync_runs`/`dlq_items` (Đồng bộ) → `translation_items`/`translation_cache` (Dịch) → `reminder_*` (Nhắc nhở) → `notifications` → `app_settings`/`users` (hạ tầng dùng chung, cần sẵn từ đầu vì mọi write path khác đều phụ thuộc `actorId`/`updatedBy`).
