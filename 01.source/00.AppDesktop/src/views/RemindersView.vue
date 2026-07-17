<script setup lang="ts">
// TODO(backend): The reminder rule engine (near-deadline / overdue / no-update, business-day calendar, anti-spam dedup, Slack/OS delivery, scan history) is NOT implemented in the Rust core yet. All rules/candidates/history/stats below are placeholder data ported from the mock. Wire to real Tauri commands (e.g. list_reminder_rules_cmd, run_reminder_scan_cmd) when the backend exists.
import { ref } from 'vue'
import { useI18n } from 'vue-i18n'
import AppShell from '../components/AppShell.vue'

const { t } = useI18n()

// Local rule enable state (placeholder — no backend yet).
const nearEnabled = ref(true)
const overEnabled = ref(true)
const noupEnabled = ref(true)

// Placeholder candidate data ported from the mock.
const candidates = [
  { sq: 'github', letter: 'G', title: 'Login screen crashes when refresh token expires', pill: 'over', pillLabel: 'Overdue', when: 'quá 1 ngày' },
  { sq: 'backlog', letter: 'B', title: 'Crash khi mở app offline lần đầu', pill: 'over', pillLabel: 'Overdue', when: 'quá 2 ngày' },
  { sq: 'github', letter: 'G', title: 'Add rate-limit backoff for GitHub connector', pill: 'near', pillLabel: 'Near', when: 'còn 7h' },
  { sq: 'github', letter: 'G', title: 'Update onboarding copy for VI locale', pill: 'near', pillLabel: 'Near', when: 'còn 5h' },
  { sq: 'backlog', letter: 'B', title: 'Cập nhật màn hình danh sách đơn hàng', pill: 'noup', pillLabel: 'No Update', when: '4 ngày' },
]

// Placeholder send history data ported from the mock.
const history = [
  { skip: false, icon: '✓', html: 'Gửi Overdue → <b>#318</b> tới Slack #proj-a-alerts', sub: '09:45 · dedup_key=318|overdue|2026-07-15' },
  { skip: false, icon: '✓', html: 'Gửi Near Deadline → <b>#324</b> (OS notification)', sub: '09:45 · còn 7h đến hạn' },
  { skip: true, icon: '⊘', html: 'Bỏ qua <b>MOB-42</b> — đã nhắc hôm nay (anti-spam)', sub: '09:45 · trùng dedup_key trong cửa sổ 24h' },
  { skip: true, icon: '⊘', html: 'Bỏ qua <b>TOOL-12</b> — status = Done (terminal)', sub: '09:45 · rule loại trừ terminal status' },
]

function runScan() {
  // no-op (backend not implemented)
}
</script>

<template>
  <AppShell>
    <header class="topbar">
      <div>
        <h1>{{ t('reminders.title') }}</h1>
        <div class="meta">{{ t('reminders.subtitle') }}</div>
      </div>
      <div class="spacer"></div>
      <button class="btn" @click="runScan">▶ {{ t('reminders.runScan') }}</button>
    </header>

    <div class="content">
      <!-- LEFT -->
      <div>
        <!-- Rules -->
        <div class="card">
          <div class="card-h">⚙ {{ t('reminders.ruleConfig') }} <span class="tag">{{ t('reminders.ruleTag') }}</span></div>

          <div class="rule" :class="{ disabled: !nearEnabled }">
            <div class="r-ic near">⏳</div>
            <div class="r-main">
              <div class="r-name">{{ t('reminders.near') }}</div>
              <div class="r-desc">{{ t('reminders.nearDesc') }}</div>
              <div class="r-cfg">
                <span class="c">{{ t('reminders.threshold') }}<span class="val">24 giờ làm việc</span></span>
                <span class="c">{{ t('reminders.scope') }}<span class="val">{{ t('reminders.allProjects') }}</span></span>
              </div>
            </div>
            <div class="switch" :class="{ off: !nearEnabled }" @click="nearEnabled = !nearEnabled"></div>
          </div>

          <div class="rule" :class="{ disabled: !overEnabled }">
            <div class="r-ic over">🔴</div>
            <div class="r-main">
              <div class="r-name">{{ t('reminders.over') }}</div>
              <div class="r-desc">{{ t('reminders.overDesc') }}</div>
              <div class="r-cfg">
                <span class="c">{{ t('reminders.repeat') }}<span class="val">mỗi 1 ngày</span></span>
                <span class="c">{{ t('reminders.scope') }}<span class="val">{{ t('reminders.allProjects') }}</span></span>
              </div>
            </div>
            <div class="switch" :class="{ off: !overEnabled }" @click="overEnabled = !overEnabled"></div>
          </div>

          <div class="rule" :class="{ disabled: !noupEnabled }">
            <div class="r-ic noup">💤</div>
            <div class="r-main">
              <div class="r-name">{{ t('reminders.noup') }}</div>
              <div class="r-desc">{{ t('reminders.noupDesc') }}</div>
              <div class="r-cfg">
                <span class="c">{{ t('reminders.threshold') }}<span class="val">3 ngày làm việc</span></span>
                <span class="c">{{ t('reminders.scope') }}<span class="val">PROJ_A, PROJ_B</span></span>
              </div>
            </div>
            <div class="switch" :class="{ off: !noupEnabled }" @click="noupEnabled = !noupEnabled"></div>
          </div>

          <div class="rule disabled">
            <div class="r-ic wait">💬</div>
            <div class="r-main">
              <div class="r-name">{{ t('reminders.wait') }} <span class="phase2-badge">{{ t('reminders.phase2') }}</span></div>
              <div class="r-desc">{{ t('reminders.waitDesc') }}</div>
            </div>
            <div class="switch off" style="pointer-events:none"></div>
          </div>
        </div>

        <!-- Candidates -->
        <div class="card">
          <div class="card-h">📋 {{ t('reminders.candidates') }} <span class="tag">09:45 · {{ t('reminders.candTag') }}</span></div>
          <div v-for="(c, i) in candidates" :key="i" class="cand">
            <span class="sq" :class="c.sq">{{ c.letter }}</span>
            <span class="ct">{{ c.title }}</span>
            <span class="pill" :class="c.pill">{{ c.pillLabel }}</span>
            <span class="when">{{ c.when }}</span>
          </div>
        </div>

        <!-- History -->
        <div class="card">
          <div class="card-h">🕓 {{ t('reminders.history') }} <span class="tag">{{ t('reminders.antiSpam') }}</span></div>
          <div v-for="(h, i) in history" :key="i" class="hist">
            <div class="ch" :class="{ skip: h.skip }">{{ h.icon }}</div>
            <div class="hm">
              <span v-html="h.html"></span>
              <div class="s">{{ h.sub }}</div>
            </div>
          </div>
        </div>
      </div>

      <!-- RIGHT -->
      <div>
        <div class="side-card">
          <div class="side-h">📡 {{ t('reminders.channels') }}</div>
          <div class="side-b" style="padding-bottom:6px">
            <div class="ch-ch">
              <div class="ch-logo os">🖥</div>
              <div>
                <div style="font-weight:600">{{ t('reminders.os') }}</div>
                <div style="font-size:11px;color:var(--text-3)">{{ t('reminders.osDesc') }}</div>
              </div>
              <span class="on">{{ t('reminders.enabled') }}</span>
            </div>
            <div class="ch-ch">
              <div class="ch-logo slack">#</div>
              <div>
                <div style="font-weight:600">{{ t('reminders.slack') }}</div>
                <div style="font-size:11px;color:var(--text-3)">#proj-a-alerts (outbound)</div>
              </div>
              <span class="on">{{ t('reminders.enabled') }}</span>
            </div>
          </div>
          <div class="note"><span class="i">⚠</span><span>{{ t('reminders.catchup') }}</span></div>
        </div>

        <div class="side-card">
          <div class="side-h">⏰ {{ t('reminders.scheduler') }}</div>
          <div class="side-b">
            <div class="mr"><span class="k">{{ t('reminders.scanCycle') }}</span><span class="v">15 phút</span></div>
            <div class="mr"><span class="k">{{ t('reminders.lastScan') }}</span><span class="v">09:45 (2' trước)</span></div>
            <div class="mr"><span class="k">{{ t('reminders.nextScan') }}</span><span class="v">10:00</span></div>
            <div class="mr"><span class="k">{{ t('reminders.singleFire') }}</span><span class="v" style="color:var(--green)">OK</span></div>
            <div class="mr"><span class="k">{{ t('reminders.workingCal') }}</span><span class="v">JP + VN</span></div>
          </div>
        </div>

        <div class="side-card">
          <div class="side-h">📊 {{ t('reminders.todayStats') }}</div>
          <div class="side-b">
            <div class="mr"><span class="k">{{ t('reminders.sentCount') }}</span><span class="v">7</span></div>
            <div class="mr"><span class="k">{{ t('reminders.skipAntiSpam') }}</span><span class="v">12</span></div>
            <div class="mr"><span class="k">{{ t('reminders.skipTerminal') }}</span><span class="v">5</span></div>
            <div class="mr"><span class="k">{{ t('reminders.sendError') }}</span><span class="v" style="color:var(--green)">0</span></div>
          </div>
        </div>
      </div>
    </div>
  </AppShell>
</template>

<style scoped>
.topbar {
  display: flex;
  align-items: center;
  gap: 14px;
  padding: 16px 24px;
  border-bottom: 1px solid var(--border);
  background: var(--surface);
}
.topbar h1 { font-size: 17px; font-weight: 650; }
.topbar .meta { font-size: 12px; color: var(--text-3); }

.content {
  padding: 20px 24px 40px;
  overflow-y: auto;
  display: grid;
  grid-template-columns: 1fr 360px;
  gap: 22px;
  align-items: start;
}

.card {
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: var(--radius);
  box-shadow: var(--shadow);
  margin-bottom: 18px;
}
.card-h {
  display: flex;
  align-items: center;
  gap: 9px;
  padding: 14px 16px;
  border-bottom: 1px solid var(--border);
  font-size: 13.5px;
  font-weight: 650;
}
.card-h .tag { margin-left: auto; font-size: 11px; font-weight: 600; color: var(--text-3); }

/* Rules */
.rule {
  display: flex;
  align-items: flex-start;
  gap: 13px;
  padding: 15px 16px;
  border-bottom: 1px solid var(--border);
}
.rule:last-child { border-bottom: none; }
.r-ic {
  width: 38px;
  height: 38px;
  border-radius: 9px;
  display: grid;
  place-items: center;
  font-size: 18px;
  flex-shrink: 0;
}
.r-ic.near { background: var(--amber-weak); color: var(--amber); }
.r-ic.over { background: var(--red-weak); color: var(--red); }
.r-ic.noup { background: var(--brand-weak); color: var(--brand); }
.r-ic.wait { background: var(--gray-weak); color: var(--text-3); }
.r-main { flex: 1; }
.r-name { font-weight: 650; font-size: 14px; }
.r-desc { font-size: 12px; color: var(--text-3); margin-top: 2px; }
.phase2-badge {
  font-size: 10.5px;
  font-weight: 600;
  color: var(--text-3);
  background: var(--gray-weak);
  padding: 2px 7px;
  border-radius: 20px;
  margin-left: 4px;
}
.r-cfg { display: flex; gap: 16px; margin-top: 9px; font-size: 12px; }
.r-cfg .c { color: var(--text-2); }
.r-cfg .c .val {
  background: var(--surface-2);
  border: 1px solid var(--border);
  border-radius: 6px;
  padding: 2px 8px;
  font-weight: 600;
  margin-left: 4px;
}
.switch {
  width: 42px;
  height: 24px;
  border-radius: 20px;
  background: var(--brand);
  position: relative;
  cursor: pointer;
  flex-shrink: 0;
  margin-top: 3px;
}
.switch::after {
  content: "";
  position: absolute;
  width: 19px;
  height: 19px;
  border-radius: 50%;
  background: #fff;
  top: 2.5px;
  right: 2.5px;
  transition: .15s;
}
.switch.off { background: var(--border-strong); }
.switch.off::after { right: auto; left: 2.5px; }
.rule.disabled { opacity: .6; }

/* Candidates */
.cand {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 12px 16px;
  border-bottom: 1px solid var(--border);
}
.cand:last-child { border-bottom: none; }
.sq {
  width: 22px;
  height: 22px;
  border-radius: 6px;
  display: grid;
  place-items: center;
  font-size: 11px;
  font-weight: 700;
  flex-shrink: 0;
}
.sq.backlog { background: #e8f4ff; color: #1b8ae0; }
.sq.github { background: #1a1f27; color: #fff; }
@media (prefers-color-scheme: dark) {
  .sq.backlog { background: #173049; }
  .sq.github { background: #0d1117; border: 1px solid var(--border); }
}
.cand .ct {
  flex: 1;
  font-size: 13px;
  font-weight: 550;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.pill {
  font-size: 10.5px;
  font-weight: 700;
  padding: 3px 8px;
  border-radius: 20px;
  flex-shrink: 0;
  text-transform: uppercase;
  letter-spacing: .3px;
}
.pill.near { background: var(--amber-weak); color: var(--amber); }
.pill.over { background: var(--red-weak); color: var(--red); }
.pill.noup { background: var(--brand-weak); color: var(--brand); }
.cand .when { font-size: 11.5px; color: var(--text-3); flex-shrink: 0; }

/* history */
.hist {
  padding: 12px 16px;
  border-bottom: 1px solid var(--border);
  display: flex;
  gap: 11px;
  align-items: center;
}
.hist:last-child { border-bottom: none; }
.ch {
  width: 26px;
  height: 26px;
  border-radius: 7px;
  background: var(--green-weak);
  color: var(--green);
  display: grid;
  place-items: center;
  flex-shrink: 0;
  font-size: 13px;
}
.ch.skip { background: var(--gray-weak); color: var(--text-3); }
.hist .hm { flex: 1; font-size: 12.5px; }
.hist .hm .s { color: var(--text-3); font-size: 11px; }

/* side */
.side-card {
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: var(--radius);
  box-shadow: var(--shadow);
  margin-bottom: 16px;
}
.side-h {
  padding: 12px 15px;
  border-bottom: 1px solid var(--border);
  font-size: 12px;
  font-weight: 650;
  text-transform: uppercase;
  letter-spacing: .4px;
  color: var(--text-3);
}
.side-b { padding: 8px 15px 14px; }
.mr {
  display: flex;
  justify-content: space-between;
  padding: 9px 0;
  border-bottom: 1px solid var(--border);
  font-size: 12.5px;
}
.mr:last-child { border-bottom: none; }
.mr .k { color: var(--text-3); }
.mr .v { font-weight: 600; }
.note {
  display: flex;
  gap: 8px;
  font-size: 11.5px;
  color: var(--text-2);
  background: var(--brand-weak);
  padding: 10px 12px;
  border-radius: 8px;
  margin: 0 15px 14px;
}
.note .i { color: var(--brand); font-weight: 700; }
.ch-ch {
  display: flex;
  align-items: center;
  gap: 9px;
  padding: 10px 12px;
  border: 1px solid var(--border);
  border-radius: 9px;
  margin-bottom: 9px;
  font-size: 12.5px;
}
.ch-logo {
  width: 26px;
  height: 26px;
  border-radius: 6px;
  display: grid;
  place-items: center;
  font-size: 13px;
  flex-shrink: 0;
}
.ch-logo.slack { background: #4a154b; color: #fff; }
.ch-logo.os { background: var(--gray-weak); }
.ch-ch .on { margin-left: auto; font-size: 11px; font-weight: 600; color: var(--green); }
</style>
