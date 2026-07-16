// init-db.js
//
// Tạo/cập nhật $jsonSchema validator + index cho toàn bộ 16 collection
// mô tả trong mongodb-schema.md.
//
// Cách chạy:
//   mongosh "<connection-string>" init-db.js
//
// Idempotent: chạy lại nhiều lần an toàn.
//   - Collection chưa tồn tại -> tạo mới kèm validator (createCollection).
//   - Collection đã tồn tại -> chỉ cập nhật lại validator (collMod), không đụng dữ liệu.
//   - Index dùng createIndex -> Mongo tự bỏ qua nếu index tương đương đã có.
//   - 2 document singleton (reminder_scheduler, app_settings) seed bằng
//     updateOne + $setOnInsert + upsert:true -> chạy lại không tạo trùng, không ghi đè giá trị đã có.
//
// Lưu ý quan trọng:
//   1) additionalProperties:false được set NGHIÊM NGẶT ở mọi cấp (kể cả object lồng nhau)
//      - đây là lựa chọn có chủ đích cho dự án mới, chưa có dữ liệu legacy. Nếu sau này
//      thêm field mới vào code, PHẢI cập nhật validator tương ứng trong file này.
//   2) MongoDB $jsonSchema KHÔNG hỗ trợ if/then/else (chỉ JSON Schema chuẩn mới có).
//      Chỗ nào cần ràng buộc field bắt buộc theo điều kiện (VD: connectors.config theo
//      "source") thì dùng anyOf liệt kê từng nhánh hợp lệ.
//   3) Field số dùng bsonType:"number" thay vì "int" nghiêm ngặt, vì driver JS/Node
//      mặc định encode số nguyên literal thành BSON double (không phải int32) trừ khi
//      ép kiểu rõ ràng (VD dùng Int32/Long). Dùng "int" ở đây sẽ khiến code app hợp lệ
//      bị validator chặn nhầm.

const dbRef = db;

function ensureCollection(name, jsonSchema) {
  const exists = dbRef.getCollectionNames().includes(name);
  const validator = { $jsonSchema: jsonSchema };
  const validationLevel = "strict";
  const validationAction = "error";

  if (exists) {
    dbRef.runCommand({
      collMod: name,
      validator: validator,
      validationLevel: validationLevel,
      validationAction: validationAction,
    });
    print(`[updated validator] ${name}`);
  } else {
    dbRef.createCollection(name, {
      validator: validator,
      validationLevel: validationLevel,
      validationAction: validationAction,
    });
    print(`[created] ${name}`);
  }
}

// ---------------------------------------------------------------------------
// 1. connectors
// ---------------------------------------------------------------------------
ensureCollection("connectors", {
  bsonType: "object",
  required: ["source", "name", "status", "enabled", "credentialRef", "config", "trackedContainers", "syncLock", "stats", "updatedBy", "createdAt", "updatedAt"],
  additionalProperties: false,
  properties: {
    _id: { bsonType: "objectId" },
    source: { bsonType: "string", enum: ["backlog", "github", "notion"] },
    name: { bsonType: "string" },
    status: { bsonType: "string", enum: ["connected", "syncing", "error", "disabled"] },
    enabled: { bsonType: "bool" },
    credentialRef: { bsonType: "string" },
    config: {
      bsonType: "object",
      required: ["pollingIntervalMinutes", "saveRawJson", "redactPii", "notifyOnNewTask"],
      additionalProperties: false,
      properties: {
        spaceUrl: { bsonType: "string" },
        org: { bsonType: "string" },
        repo: { bsonType: "string" },
        pollingIntervalMinutes: { bsonType: "number", enum: [1, 5, 15, 60] },
        saveRawJson: { bsonType: "bool" },
        redactPii: { bsonType: "bool" },
        notifyOnNewTask: { bsonType: "bool" },
      },
      // MongoDB $jsonSchema không hỗ trợ if/then/else -> dùng anyOf để diễn tả
      // "spaceUrl bắt buộc khi source=backlog" / "org+repo bắt buộc khi source=github".
      anyOf: [
        { required: ["spaceUrl"] },
        { required: ["org", "repo"] },
        { properties: { spaceUrl: { bsonType: "string" }, org: { bsonType: "string" }, repo: { bsonType: "string" } } }, // source=notion: chưa bắt buộc field riêng
      ],
    },
    trackedContainers: {
      bsonType: "array",
      items: {
        bsonType: "object",
        required: ["containerKey", "projectId"],
        additionalProperties: false,
        properties: {
          containerKey: { bsonType: "string" },
          projectId: { bsonType: ["objectId", "null"] },
        },
      },
    },
    syncLock: {
      bsonType: "object",
      required: ["isLocked", "acquiredAt", "runId"],
      additionalProperties: false,
      properties: {
        isLocked: { bsonType: "bool" },
        acquiredAt: { bsonType: ["date", "null"] },
        runId: { bsonType: ["objectId", "null"] },
      },
    },
    stats: {
      bsonType: "object",
      required: ["totalTasksSynced", "lastSyncAt", "watermark", "availableProjectsCount"],
      additionalProperties: false,
      properties: {
        totalTasksSynced: { bsonType: "number" },
        lastSyncAt: { bsonType: "date" },
        watermark: { bsonType: "date" },
        availableProjectsCount: { bsonType: "number" },
      },
    },
    updatedBy: { bsonType: ["objectId", "null"] },
    createdAt: { bsonType: "date" },
    updatedAt: { bsonType: "date" },
  },
});

db.connectors.createIndex({ source: 1, "config.spaceUrl": 1 }, { unique: true, sparse: true });
db.connectors.createIndex({ source: 1, "config.org": 1, "config.repo": 1 }, { unique: true, sparse: true });
db.connectors.createIndex({ "syncLock.isLocked": 1 });

// ---------------------------------------------------------------------------
// 2. tasks
// ---------------------------------------------------------------------------
ensureCollection("tasks", {
  bsonType: "object",
  required: ["projectId", "projectKey", "title", "description", "status", "priority", "assigneeId", "assigneeRawRef", "dueDate", "complexity", "role", "source", "mappingTrace", "dedupKey", "createdAt", "updatedAt"],
  additionalProperties: false,
  properties: {
    _id: { bsonType: "objectId" },
    projectId: { bsonType: "objectId" },
    projectKey: { bsonType: "string" },
    title: { bsonType: "string" },
    description: {
      bsonType: "object",
      required: ["original"],
      additionalProperties: false,
      properties: {
        original: {
          bsonType: "object",
          required: ["lang", "text"],
          additionalProperties: false,
          properties: {
            lang: { bsonType: "string" },
            text: { bsonType: "string" },
          },
        },
        translations: {
          bsonType: "object",
          additionalProperties: {
            bsonType: "object",
            additionalProperties: false,
            properties: {
              text: { bsonType: "string" },
              status: { bsonType: "string" },
            },
          },
        },
      },
    },
    status: { bsonType: "string", enum: ["Open", "In Progress", "Review", "Testing", "Done", "Re-open"] },
    priority: { bsonType: ["string", "null"], enum: ["High", "Medium", "Low", null] },
    assigneeId: { bsonType: ["objectId", "null"] },
    assigneeRawRef: { bsonType: ["string", "null"] },
    dueDate: { bsonType: ["date", "null"] },
    complexity: { bsonType: "null" },
    role: { bsonType: "null" },
    source: {
      bsonType: "object",
      required: ["type", "externalId", "containerKey", "externalUrl", "revision", "lastSyncAt", "watermark"],
      additionalProperties: false,
      properties: {
        type: { bsonType: "string", enum: ["github", "backlog"] },
        externalId: { bsonType: "string" },
        containerKey: { bsonType: "string" },
        externalUrl: { bsonType: "string" },
        revision: { bsonType: "string" },
        lastSyncAt: { bsonType: "date" },
        watermark: { bsonType: "date" },
      },
    },
    mappingTrace: {
      bsonType: "array",
      items: {
        bsonType: "object",
        required: ["field", "rawValue", "canonicalValue"],
        additionalProperties: false,
        properties: {
          field: { bsonType: "string" },
          rawValue: {},
          canonicalValue: {},
        },
      },
    },
    dedupKey: { bsonType: "string" },
    createdAt: { bsonType: "date" },
    updatedAt: { bsonType: "date" },
  },
});

db.tasks.createIndex({ dedupKey: 1 }, { unique: true });
db.tasks.createIndex({ projectId: 1, status: 1 });
db.tasks.createIndex({ dueDate: 1 }, { partialFilterExpression: { dueDate: { $type: "date" } } });
db.tasks.createIndex({ assigneeId: 1 });
db.tasks.createIndex({ title: "text" });

// ---------------------------------------------------------------------------
// 3. task_events
// ---------------------------------------------------------------------------
ensureCollection("task_events", {
  bsonType: "object",
  required: ["taskId", "projectId", "type", "actorId", "payload", "syncMethod", "externalEventRef", "occurredAt", "recordedAt"],
  additionalProperties: false,
  properties: {
    _id: { bsonType: "objectId" },
    taskId: { bsonType: "objectId" },
    projectId: { bsonType: "objectId" },
    type: { bsonType: "string", enum: ["created", "status_change", "assignee_change", "due_date_change", "comment"] },
    actorId: { bsonType: ["objectId", "null"] },
    // Shape của payload phụ thuộc "type" (created:{}, *_change:{from,to}, comment:{text,externalCommentId}).
    // Để object tự do thay vì anyOf chặt vì các field con là tuỳ biến/không đồng nhất kiểu qua các loại.
    payload: { bsonType: "object" },
    syncMethod: { bsonType: "string", enum: ["incremental", "initial", "manual"] },
    externalEventRef: { bsonType: ["string", "null"] },
    occurredAt: { bsonType: "date" },
    recordedAt: { bsonType: "date" },
  },
});

db.task_events.createIndex({ taskId: 1, occurredAt: -1 });
db.task_events.createIndex({ projectId: 1, occurredAt: -1 });
db.task_events.createIndex({ externalEventRef: 1 }, { unique: true, sparse: true });

// ---------------------------------------------------------------------------
// 4. sync_runs
// ---------------------------------------------------------------------------
ensureCollection("sync_runs", {
  bsonType: "object",
  required: ["connectorId", "source", "type", "startedAt", "finishedAt", "durationMs", "created", "updated", "skipped", "result", "retryCount"],
  additionalProperties: false,
  properties: {
    _id: { bsonType: "objectId" },
    connectorId: { bsonType: "objectId" },
    source: { bsonType: "string" },
    type: { bsonType: "string", enum: ["initial", "incremental"] },
    startedAt: { bsonType: "date" },
    finishedAt: { bsonType: "date" },
    durationMs: { bsonType: "number" },
    created: { bsonType: "number" },
    updated: { bsonType: "number" },
    skipped: { bsonType: "number" },
    result: { bsonType: "string", enum: ["success", "partial_error", "error"] },
    retryCount: { bsonType: "number" },
  },
});

db.sync_runs.createIndex({ connectorId: 1, startedAt: -1 });
// Retention: giữ 180 ngày (điều chỉnh theo nhu cầu thực tế của dự án).
db.sync_runs.createIndex({ startedAt: 1 }, { expireAfterSeconds: 60 * 60 * 24 * 180 });

// ---------------------------------------------------------------------------
// 5. dlq_items
// ---------------------------------------------------------------------------
ensureCollection("dlq_items", {
  bsonType: "object",
  required: ["connectorId", "projectId", "syncRunId", "source", "externalRef", "stage", "errorType", "errorMessage", "attempts", "firstFailedAt", "lastFailedAt", "status"],
  additionalProperties: false,
  properties: {
    _id: { bsonType: "objectId" },
    connectorId: { bsonType: "objectId" },
    projectId: { bsonType: ["objectId", "null"] },
    syncRunId: { bsonType: ["objectId", "null"] },
    source: { bsonType: "string" },
    externalRef: { bsonType: "string" },
    stage: { bsonType: "string", enum: ["fetch", "normalize"] },
    errorType: { bsonType: "string" },
    errorMessage: { bsonType: "string" },
    attempts: { bsonType: "number" },
    firstFailedAt: { bsonType: "date" },
    lastFailedAt: { bsonType: "date" },
    status: { bsonType: "string", enum: ["pending", "retrying", "resolved"] },
  },
});

db.dlq_items.createIndex({ connectorId: 1, externalRef: 1, stage: 1 }, { unique: true });
db.dlq_items.createIndex({ status: 1 });
db.dlq_items.createIndex({ projectId: 1 }, { sparse: true });
db.dlq_items.createIndex({ syncRunId: 1 }, { sparse: true });

// ---------------------------------------------------------------------------
// 6. translation_items
// ---------------------------------------------------------------------------
ensureCollection("translation_items", {
  bsonType: "object",
  required: ["taskId", "projectId", "field", "sourceLang", "targetLang", "sourceText", "sourceContentHash", "targetText", "status", "editedByUserId", "sourceStale", "translatedBy", "translatedAt", "updatedAt"],
  additionalProperties: false,
  properties: {
    _id: { bsonType: "objectId" },
    taskId: { bsonType: "objectId" },
    projectId: { bsonType: "objectId" },
    field: { bsonType: "string", enum: ["title", "description"] },
    sourceLang: { bsonType: "string" },
    targetLang: { bsonType: "string" },
    sourceText: { bsonType: "string" },
    sourceContentHash: { bsonType: "string" },
    targetText: { bsonType: ["string", "null"] },
    status: { bsonType: "string", enum: ["pending", "done", "edited", "cache"] },
    editedByUserId: { bsonType: ["objectId", "null"] },
    sourceStale: { bsonType: "bool" },
    translatedBy: { bsonType: ["string", "null"] },
    translatedAt: { bsonType: ["date", "null"] },
    updatedAt: { bsonType: "date" },
  },
});

db.translation_items.createIndex({ taskId: 1, field: 1 }, { unique: true });
db.translation_items.createIndex({ sourceContentHash: 1 });
db.translation_items.createIndex({ status: 1, projectId: 1 });

// ---------------------------------------------------------------------------
// 7. translation_cache
// ---------------------------------------------------------------------------
ensureCollection("translation_cache", {
  bsonType: "object",
  required: ["contentHash", "targetLang", "targetText", "createdAt"],
  additionalProperties: false,
  properties: {
    _id: { bsonType: "objectId" },
    contentHash: { bsonType: "string" },
    targetLang: { bsonType: "string" },
    targetText: { bsonType: "string" },
    createdAt: { bsonType: "date" },
  },
});

db.translation_cache.createIndex({ contentHash: 1, targetLang: 1 }, { unique: true });

// ---------------------------------------------------------------------------
// 8. notifications
// ---------------------------------------------------------------------------
ensureCollection("notifications", {
  bsonType: "object",
  required: ["kind", "sourceEventId", "dlqItemId", "read", "actorId", "projectId", "taskId", "title", "linkTo", "createdAt"],
  additionalProperties: false,
  properties: {
    _id: { bsonType: "objectId" },
    kind: { bsonType: "string", enum: ["task_created", "assign", "comment", "status_change", "sync_error"] },
    sourceEventId: { bsonType: ["objectId", "null"] },
    dlqItemId: { bsonType: ["objectId", "null"] },
    read: { bsonType: "bool" },
    actorId: { bsonType: ["objectId", "null"] },
    projectId: { bsonType: ["objectId", "null"] },
    taskId: { bsonType: ["objectId", "null"] },
    title: { bsonType: "string" },
    linkTo: { bsonType: "string" },
    createdAt: { bsonType: "date" },
  },
});

db.notifications.createIndex({ sourceEventId: 1 }, { unique: true, sparse: true });
db.notifications.createIndex({ dlqItemId: 1 }, { unique: true, sparse: true });
db.notifications.createIndex({ read: 1, createdAt: -1 });
db.notifications.createIndex({ kind: 1, createdAt: -1 });

// ---------------------------------------------------------------------------
// 9. reminder_rules
// ---------------------------------------------------------------------------
ensureCollection("reminder_rules", {
  bsonType: "object",
  required: ["type", "enabled", "phase", "config", "scope", "updatedBy", "updatedAt"],
  additionalProperties: false,
  properties: {
    _id: { bsonType: "objectId" },
    type: { bsonType: "string", enum: ["near_deadline", "overdue", "no_update", "waiting_reply"] },
    enabled: { bsonType: "bool" },
    phase: { bsonType: "number", enum: [1, 2] },
    config: {
      bsonType: "object",
      additionalProperties: false,
      properties: {
        thresholdHours: { bsonType: ["number", "null"] },
        repeatIntervalDays: { bsonType: ["number", "null"] },
        thresholdDays: { bsonType: ["number", "null"] },
      },
    },
    scope: {
      bsonType: "object",
      required: ["allProjects", "projectIds"],
      additionalProperties: false,
      properties: {
        allProjects: { bsonType: "bool" },
        projectIds: { bsonType: "array", items: { bsonType: "objectId" } },
      },
    },
    updatedBy: { bsonType: ["objectId", "null"] },
    updatedAt: { bsonType: "date" },
  },
});

db.reminder_rules.createIndex({ type: 1 }, { unique: true });

// reminder_rules chỉ có đúng 4 document cố định theo type -> seed idempotent từng document.
const REMINDER_RULE_SEEDS = [
  { type: "near_deadline", phase: 1, config: { thresholdHours: 24, repeatIntervalDays: null, thresholdDays: null } },
  { type: "overdue", phase: 1, config: { thresholdHours: null, repeatIntervalDays: 1, thresholdDays: null } },
  { type: "no_update", phase: 1, config: { thresholdHours: null, repeatIntervalDays: null, thresholdDays: 3 } },
  { type: "waiting_reply", phase: 2, config: { thresholdHours: null, repeatIntervalDays: null, thresholdDays: null } },
];
REMINDER_RULE_SEEDS.forEach((seed) => {
  db.reminder_rules.updateOne(
    { type: seed.type },
    {
      $setOnInsert: {
        type: seed.type,
        enabled: false,
        phase: seed.phase,
        config: seed.config,
        scope: { allProjects: true, projectIds: [] },
        updatedBy: null,
        updatedAt: new Date(0),
      },
    },
    { upsert: true }
  );
});

// ---------------------------------------------------------------------------
// 10. reminder_scheduler (singleton, _id: "singleton")
// ---------------------------------------------------------------------------
ensureCollection("reminder_scheduler", {
  bsonType: "object",
  required: ["_id", "scanIntervalMinutes", "lock", "lastScanAt", "todayStats"],
  additionalProperties: false,
  properties: {
    _id: { bsonType: "string", enum: ["singleton"] },
    scanIntervalMinutes: { bsonType: "number" },
    lock: {
      bsonType: "object",
      required: ["isLocked", "acquiredAt"],
      additionalProperties: false,
      properties: {
        isLocked: { bsonType: "bool" },
        acquiredAt: { bsonType: ["date", "null"] },
      },
    },
    lastScanAt: { bsonType: "date" },
    todayStats: {
      bsonType: "object",
      required: ["statDate", "sent", "skippedAntiSpam", "skippedTerminal", "errors"],
      additionalProperties: false,
      properties: {
        statDate: { bsonType: "string" },
        sent: { bsonType: "number" },
        skippedAntiSpam: { bsonType: "number" },
        skippedTerminal: { bsonType: "number" },
        errors: { bsonType: "number" },
      },
    },
  },
});

db.reminder_scheduler.updateOne(
  { _id: "singleton" },
  {
    $setOnInsert: {
      scanIntervalMinutes: 15,
      lock: { isLocked: false, acquiredAt: null },
      lastScanAt: new Date(0),
      todayStats: { statDate: "1970-01-01", sent: 0, skippedAntiSpam: 0, skippedTerminal: 0, errors: 0 },
    },
  },
  { upsert: true }
);

// ---------------------------------------------------------------------------
// 11. reminder_scans
// ---------------------------------------------------------------------------
ensureCollection("reminder_scans", {
  bsonType: "object",
  required: ["scannedAt", "candidatesEvaluated", "decisions", "stats"],
  additionalProperties: false,
  properties: {
    _id: { bsonType: "objectId" },
    scannedAt: { bsonType: "date" },
    candidatesEvaluated: { bsonType: "number" },
    decisions: {
      bsonType: "array",
      items: {
        bsonType: "object",
        required: ["taskId", "ruleType", "action", "skipReason", "channels"],
        additionalProperties: false,
        properties: {
          taskId: { bsonType: "objectId" },
          ruleType: { bsonType: "string", enum: ["near_deadline", "overdue", "no_update", "waiting_reply"] },
          action: { bsonType: "string", enum: ["sent", "skipped"] },
          skipReason: { bsonType: ["string", "null"] },
          channels: { bsonType: "array", items: { bsonType: "string", enum: ["os_notification", "slack"] } },
        },
      },
    },
    stats: {
      bsonType: "object",
      required: ["sent", "skippedAntiSpam", "skippedTerminal", "errors"],
      additionalProperties: false,
      properties: {
        sent: { bsonType: "number" },
        skippedAntiSpam: { bsonType: "number" },
        skippedTerminal: { bsonType: "number" },
        errors: { bsonType: "number" },
      },
    },
  },
});

db.reminder_scans.createIndex({ scannedAt: -1 });
// Retention: giữ 90 ngày (điều chỉnh theo nhu cầu thực tế của dự án).
db.reminder_scans.createIndex({ scannedAt: 1 }, { expireAfterSeconds: 60 * 60 * 24 * 90 });

// ---------------------------------------------------------------------------
// 12. reminder_sent_log
// ---------------------------------------------------------------------------
ensureCollection("reminder_sent_log", {
  bsonType: "object",
  required: ["taskId", "ruleType", "dateBucket", "channels", "sentAt"],
  additionalProperties: false,
  properties: {
    _id: { bsonType: "objectId" },
    taskId: { bsonType: "objectId" },
    ruleType: { bsonType: "string", enum: ["near_deadline", "overdue", "no_update"] },
    dateBucket: { bsonType: "string" },
    channels: { bsonType: "array", items: { bsonType: "string", enum: ["os_notification", "slack"] } },
    sentAt: { bsonType: "date" },
  },
});

db.reminder_sent_log.createIndex({ taskId: 1, ruleType: 1, dateBucket: 1 }, { unique: true });

// ---------------------------------------------------------------------------
// 13. projects
// ---------------------------------------------------------------------------
ensureCollection("projects", {
  bsonType: "object",
  required: ["key", "name", "timezone", "sources", "memberIds", "settings", "stats", "createdAt", "updatedAt"],
  additionalProperties: false,
  properties: {
    _id: { bsonType: "objectId" },
    key: { bsonType: "string" },
    name: { bsonType: "string" },
    timezone: { bsonType: "string" },
    sources: {
      bsonType: "array",
      items: {
        bsonType: "object",
        required: ["connectorId", "source", "containerKey"],
        additionalProperties: false,
        properties: {
          connectorId: { bsonType: "objectId" },
          source: { bsonType: "string" },
          containerKey: { bsonType: "string" },
        },
      },
    },
    memberIds: { bsonType: "array", items: { bsonType: "objectId" } },
    settings: {
      bsonType: "object",
      required: ["translationEnabled", "reminderEnabled", "reminderChannelOverride"],
      additionalProperties: false,
      properties: {
        translationEnabled: { bsonType: "bool" },
        reminderEnabled: { bsonType: "bool" },
        reminderChannelOverride: { bsonType: ["string", "null"] },
      },
    },
    stats: {
      bsonType: "object",
      required: ["totalOpen", "overdue", "dueToday", "doneLast7d", "closedPercent", "byStatus"],
      additionalProperties: false,
      properties: {
        totalOpen: { bsonType: "number" },
        overdue: { bsonType: "number" },
        dueToday: { bsonType: "number" },
        doneLast7d: { bsonType: "number" },
        closedPercent: { bsonType: "number" },
        byStatus: { bsonType: "object" },
      },
    },
    createdAt: { bsonType: "date" },
    updatedAt: { bsonType: "date" },
  },
});

db.projects.createIndex({ key: 1 }, { unique: true });

// ---------------------------------------------------------------------------
// 14. members
// ---------------------------------------------------------------------------
ensureCollection("members", {
  bsonType: "object",
  required: ["displayName", "identities", "matchStatus", "avatarColor", "createdAt", "updatedAt"],
  additionalProperties: false,
  properties: {
    _id: { bsonType: "objectId" },
    displayName: { bsonType: "string" },
    identities: {
      bsonType: "object",
      required: ["github", "backlog"],
      additionalProperties: false,
      properties: {
        github: { bsonType: ["string", "null"] },
        backlog: { bsonType: ["string", "null"] },
      },
    },
    matchStatus: { bsonType: "string", enum: ["confirmed", "unconfirmed"] },
    avatarColor: { bsonType: "string" },
    createdAt: { bsonType: "date" },
    updatedAt: { bsonType: "date" },
  },
});

db.members.createIndex({ "identities.github": 1 }, { unique: true, sparse: true });
db.members.createIndex({ "identities.backlog": 1 }, { unique: true, sparse: true });

// ---------------------------------------------------------------------------
// 15. app_settings (singleton, _id: "singleton")
// ---------------------------------------------------------------------------
ensureCollection("app_settings", {
  bsonType: "object",
  required: ["_id", "general", "startup", "aiProvider", "budget", "workingCalendar", "channels", "about", "updatedBy", "updatedAt"],
  additionalProperties: false,
  properties: {
    _id: { bsonType: "string", enum: ["singleton"] },
    general: {
      bsonType: "object",
      required: ["language", "theme", "defaultTimezone"],
      additionalProperties: false,
      properties: {
        language: { bsonType: "string" },
        theme: { bsonType: "string", enum: ["system", "light", "dark"] },
        defaultTimezone: { bsonType: "string" },
      },
    },
    startup: {
      bsonType: "object",
      required: ["autostart", "minimizeToTray"],
      additionalProperties: false,
      properties: {
        autostart: { bsonType: "bool" },
        minimizeToTray: { bsonType: "bool" },
      },
    },
    aiProvider: {
      bsonType: "object",
      required: ["provider", "model", "apiKeyRef", "noTrainDpa", "redactPii"],
      additionalProperties: false,
      properties: {
        provider: { bsonType: "string", enum: ["claude", "openai", "ollama"] },
        model: { bsonType: "string" },
        apiKeyRef: { bsonType: "string" },
        noTrainDpa: { bsonType: "bool" },
        redactPii: { bsonType: "bool" },
      },
    },
    budget: {
      bsonType: "object",
      required: ["monthlyCapUsdCents", "usedUsdCents", "resetMonth"],
      additionalProperties: false,
      properties: {
        monthlyCapUsdCents: { bsonType: "number" },
        usedUsdCents: { bsonType: "number" },
        resetMonth: { bsonType: "string" },
      },
    },
    workingCalendar: {
      bsonType: "object",
      required: ["workHours", "holidayCalendars", "updateFrequency"],
      additionalProperties: false,
      properties: {
        workHours: {
          bsonType: "object",
          required: ["start", "end"],
          additionalProperties: false,
          properties: {
            start: { bsonType: "string" },
            end: { bsonType: "string" },
          },
        },
        holidayCalendars: {
          bsonType: "object",
          required: ["jp", "vn"],
          additionalProperties: false,
          properties: {
            jp: { bsonType: "bool" },
            vn: { bsonType: "bool" },
          },
        },
        updateFrequency: { bsonType: "string", enum: ["manual", "yearly"] },
      },
    },
    channels: {
      bsonType: "object",
      required: ["osNotification", "slackWebhookRef", "defaultChannel"],
      additionalProperties: false,
      properties: {
        osNotification: { bsonType: "bool" },
        slackWebhookRef: { bsonType: "string" },
        defaultChannel: { bsonType: "string" },
      },
    },
    about: {
      bsonType: "object",
      required: ["autoUpdate"],
      additionalProperties: false,
      properties: {
        autoUpdate: { bsonType: "bool" },
      },
    },
    updatedBy: { bsonType: ["objectId", "null"] },
    updatedAt: { bsonType: "date" },
  },
});

db.app_settings.updateOne(
  { _id: "singleton" },
  {
    $setOnInsert: {
      general: { language: "vi", theme: "system", defaultTimezone: "Asia/Tokyo" },
      startup: { autostart: true, minimizeToTray: true },
      aiProvider: {
        provider: "claude",
        model: "claude-opus-4-8",
        apiKeyRef: "keychain://ai-provider/api-key",
        noTrainDpa: true,
        redactPii: true,
      },
      budget: { monthlyCapUsdCents: 2000, usedUsdCents: 0, resetMonth: "1970-01" },
      workingCalendar: {
        workHours: { start: "09:00", end: "18:00" },
        holidayCalendars: { jp: true, vn: true },
        updateFrequency: "yearly",
      },
      channels: {
        osNotification: true,
        slackWebhookRef: "keychain://slack/webhook-url",
        defaultChannel: "#proj-alerts",
      },
      about: { autoUpdate: true },
      updatedBy: null,
      updatedAt: new Date(0),
    },
  },
  { upsert: true }
);

// ---------------------------------------------------------------------------
// 16. users
// ---------------------------------------------------------------------------
ensureCollection("users", {
  bsonType: "object",
  required: ["displayName", "memberId", "identities", "role", "session", "lastLoginAt", "createdAt", "updatedAt"],
  additionalProperties: false,
  properties: {
    _id: { bsonType: "objectId" },
    displayName: { bsonType: "string" },
    memberId: { bsonType: ["objectId", "null"] },
    identities: {
      bsonType: "object",
      required: ["github", "backlog"],
      additionalProperties: false,
      properties: {
        github: { bsonType: ["string", "null"] },
        backlog: { bsonType: ["string", "null"] },
      },
    },
    role: { bsonType: "string", enum: ["admin", "member"] },
    session: {
      bsonType: "object",
      required: ["tokenHash", "issuedAt", "expiresAt"],
      additionalProperties: false,
      properties: {
        tokenHash: { bsonType: ["string", "null"] },
        issuedAt: { bsonType: ["date", "null"] },
        expiresAt: { bsonType: ["date", "null"] },
      },
    },
    lastLoginAt: { bsonType: ["date", "null"] },
    createdAt: { bsonType: "date" },
    updatedAt: { bsonType: "date" },
  },
});

db.users.createIndex({ "identities.github": 1 }, { unique: true, sparse: true });
db.users.createIndex({ "identities.backlog": 1 }, { unique: true, sparse: true });
db.users.createIndex({ "session.tokenHash": 1 }, { unique: true, sparse: true });

print("=== Hoàn tất: 16 collection đã có validator + index ===");
