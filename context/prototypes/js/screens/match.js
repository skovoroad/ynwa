/* Screen 3: Match Broadcast View (simulation loop, HUD, stats sidebar, timeline scrubbing) */
(function (App) {
  'use strict';

  const { MATCH_DURATION, TEMPLATES } = App.Config;
  const { clamp, formatClock, createTacticFromTemplate } = App.Model;
  const { state, matchSelection, getPrimaryVersion, getMatchPair } = App.State;
  const { $, $$ } = App.UI;

  let canvas = null;
  let ctx = null;
  let cssSize = { w: 640, h: 416 };
  let matchState = null;
  let viewMode = '2d'; // '2d' | '3d'
  let rafId = null;
  let lastFrameTs = 0;
  let lastStatsKey = '';

  function drawFrame() {
    if (!matchState || !ctx) return;
    if (viewMode === '3d') {
      App.MatchRenderer3D.draw(ctx, cssSize, matchState);
    } else {
      App.MatchRenderer2D.draw(ctx, cssSize, matchState);
    }
  }

  function resize() {
    const stage = document.querySelector('.match-stage');
    const col = $('match-pitch-col');
    if (!stage || !col || !canvas) return;

    const availW = Math.max(240, stage.clientWidth - 36);
    const availH = Math.max(160, stage.clientHeight - 28);
    const aspect = 40 / 26;

    let w = availW;
    let h = w / aspect;
    if (h > availH) {
      h = availH;
      w = h * aspect;
    }

    const fw = Math.floor(w);
    const fh = Math.floor(h);
    const dpr = window.devicePixelRatio || 1;
    cssSize = { w: fw, h: fh };

    canvas.style.width = `${fw}px`;
    canvas.style.height = `${fh}px`;
    canvas.width = Math.round(fw * dpr);
    canvas.height = Math.round(fh * dpr);
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    col.style.width = `${fw}px`;

    if (matchState) drawFrame();
  }

  function renderStats(t) {
    if (!matchState) return;
    const progress = clamp(t / MATCH_DURATION, 0, 1);
    const goalsA = matchState.goalTimesA.filter((g) => g <= t).length;
    const goalsB = matchState.goalTimesB.filter((g) => g <= t).length;

    const possA = Math.round(52 + 6 * Math.sin(t * 0.08));
    const possB = 100 - possA;
    const shotsA = Math.floor(progress * 9) + goalsA;
    const shotsB = Math.floor(progress * 6) + goalsB;
    const onTargetA = Math.min(shotsA, Math.floor(progress * 4) + goalsA);
    const onTargetB = Math.min(shotsB, Math.floor(progress * 3) + goalsB);
    const passesA = Math.floor(progress * 112);
    const passesB = Math.floor(progress * 94);
    const tacklesA = Math.floor(progress * 14);
    const tacklesB = Math.floor(progress * 12);
    const cornersA = Math.floor(progress * 4);
    const cornersB = Math.floor(progress * 3);

    const key = `${possA}|${shotsA}|${shotsB}|${onTargetA}|${onTargetB}|${passesA}|${passesB}|${tacklesA}|${tacklesB}|${cornersA}|${cornersB}`;
    if (key === lastStatsKey) return;
    lastStatsKey = key;

    const rows = [
      { label: 'Владение', a: possA, b: possB, fmtA: `${possA}%`, fmtB: `${possB}%` },
      { label: 'Удары', a: shotsA, b: shotsB },
      { label: 'В створ', a: onTargetA, b: onTargetB },
      { label: 'Передачи', a: passesA, b: passesB },
      { label: 'Отборы', a: tacklesA, b: tacklesB },
      { label: 'Угловые', a: cornersA, b: cornersB },
    ];

    $('match-stats-list').innerHTML = rows.map((r) => {
      const total = r.a + r.b;
      const pctA = total > 0 ? Math.round((r.a / total) * 100) : 50;
      const pctB = total > 0 ? Math.round((r.b / total) * 100) : 50;
      const leadA = r.a >= r.b ? ' lead' : '';
      const leadB = r.b >= r.a ? ' lead' : '';
      return `
        <div class="stat-row">
          <div class="stat-values">
            <span class="stat-val${leadA}">${r.fmtA || r.a}</span>
            <span class="stat-label">${r.label}</span>
            <span class="stat-val right${leadB}">${r.fmtB || r.b}</span>
          </div>
          <div class="stat-bars">
            <div class="stat-bar-half left"><div class="stat-bar-fill ucl-home" style="width: ${pctA}%;"></div></div>
            <div class="stat-bar-half right"><div class="stat-bar-fill ucl-away" style="width: ${pctB}%;"></div></div>
          </div>
        </div>
      `;
    }).join('');
  }

  function updateHud() {
    if (!matchState) return;
    const t = matchState.playTime;
    const isFinished = matchState.simTime >= MATCH_DURATION && t >= MATCH_DURATION;
    const scoreA = matchState.goalTimesA.filter((g) => g <= t).length;
    const scoreB = matchState.goalTimesB.filter((g) => g <= t).length;

    $('tv-score').textContent = `${scoreA} : ${scoreB}`;
    const clockEl = $('tv-clock');
    const fulltimeEl = $('tv-fulltime-label');
    const pauseBtn = $('btn-match-pause');

    if (isFinished) {
      clockEl.textContent = formatClock(t);
      clockEl.classList.remove('paused');
      fulltimeEl.classList.add('visible');
      pauseBtn.textContent = '↺ Повтор';
    } else if (matchState.paused) {
      clockEl.textContent = `⏸ ${formatClock(t)}`;
      clockEl.classList.add('paused');
      fulltimeEl.classList.remove('visible');
      pauseBtn.textContent = '▶ Продолжить';
    } else {
      clockEl.textContent = formatClock(t);
      clockEl.classList.remove('paused');
      fulltimeEl.classList.remove('visible');
      pauseBtn.textContent = '⏸ Пауза';
    }

    const simPct = (matchState.simTime / MATCH_DURATION) * 100;
    const playPct = (matchState.playTime / MATCH_DURATION) * 100;
    $('timeline-simulated').style.width = `${simPct}%`;
    $('timeline-played').style.width = `${playPct}%`;
    $('timeline-sim-marker').style.left = `${simPct}%`;
    $('timeline-thumb').style.left = `${playPct}%`;

    $('timeline-current').textContent = formatClock(t);
    $('timeline-sim-limit').textContent = `${formatClock(matchState.simTime)} / ${formatClock(MATCH_DURATION)}`;

    renderStats(t);
  }

  function tick(ts) {
    const dt = Math.min(0.05, (ts - lastFrameTs) / 1000);
    lastFrameTs = ts;

    if (matchState && !matchState.paused && matchState.playTime < MATCH_DURATION) {
      matchState.playTime = Math.min(MATCH_DURATION, matchState.playTime + dt * 2.5);
      if (matchState.playTime > matchState.simTime) {
        matchState.simTime = matchState.playTime;
      }
    }

    drawFrame();
    $('match-editor-divider').hidden = state.isDemoMatch;
    $('btn-match-editor').hidden = state.isDemoMatch;

    updateHud();
    rafId = requestAnimationFrame(tick);
  }

  function stop() {
    if (rafId) {
      cancelAnimationFrame(rafId);
      rafId = null;
    }
  }

  function start() {
    let teamA;
    let tacA;
    let teamB;
    let tacB;

    if (state.isDemoMatch) {
      teamA = {
        id: 'demo-a',
        name: '4-3-3 Прессинг',
        short: '433',
        color: '#ef4444',
        tactics: [createTacticFromTemplate('4-3-3 Прессинг', TEMPLATES[0])],
      };
      teamB = {
        id: 'demo-b',
        name: '4-4-2 Классика',
        short: '442',
        color: '#38bdf8',
        tactics: [createTacticFromTemplate('4-4-2 Классика', TEMPLATES[1])],
      };
      tacA = teamA.tactics[0];
      tacB = teamB.tactics[0];
    } else {
      ({ teamA, tacA, teamB, tacB } = getMatchPair());
    }

    $('tv-name-a').textContent = teamA.short;
    $('tv-name-b').textContent = teamB.short;
    $('tv-kit-a').style.background = teamA.color;
    $('tv-kit-b').style.background = teamB.color;

    $('stats-name-a').textContent = teamA.short;
    $('stats-name-b').textContent = teamB.short;
    $('stats-kit-a').style.background = teamA.color;
    $('stats-kit-b').style.background = teamB.color;

    lastStatsKey = '';
    matchState = {
      teamA,
      teamB,
      playersA: getPrimaryVersion(tacA).players,
      playersB: getPrimaryVersion(tacB).players,
      playTime: 0,
      simTime: 0, // Furthest simulated frontier (scrubbing forward past this is forbidden)
      paused: false,
      goalTimesA: [28, 86],
      goalTimesB: [54],
    };

    $('match-editor-divider').hidden = state.isDemoMatch;
    $('btn-match-editor').hidden = state.isDemoMatch;

    updateHud();
    resize();
    lastFrameTs = performance.now();
    stop();
    rafId = requestAnimationFrame(tick);
  }

  function togglePauseOrReplay() {
    if (!matchState) return;
    if (matchState.simTime >= MATCH_DURATION && matchState.playTime >= MATCH_DURATION) {
      matchState.playTime = 0;
      matchState.paused = false;
    } else {
      matchState.paused = !matchState.paused;
    }
    $('match-editor-divider').hidden = state.isDemoMatch;
    $('btn-match-editor').hidden = state.isDemoMatch;

    updateHud();
  }

  function scrubByDelta(deltaSec) {
    if (!matchState) return;
    matchState.playTime = clamp(matchState.playTime + deltaSec, 0, matchState.simTime);
    drawFrame();
    $('match-editor-divider').hidden = state.isDemoMatch;
    $('btn-match-editor').hidden = state.isDemoMatch;

    updateHud();
  }

  function initTimelineScrubbing() {
    const bar = $('timeline-bar');
    let scrubbing = false;

    function scrubToClientX(clientX) {
      if (!matchState) return;
      const rect = bar.getBoundingClientRect();
      const ratio = clamp((clientX - rect.left) / rect.width, 0, 1);
      matchState.playTime = Math.min(ratio * MATCH_DURATION, matchState.simTime);
      drawFrame();
      $('match-editor-divider').hidden = state.isDemoMatch;
    $('btn-match-editor').hidden = state.isDemoMatch;

    updateHud();
    }

    bar.addEventListener('pointerdown', (e) => {
      scrubbing = true;
      bar.setPointerCapture(e.pointerId);
      scrubToClientX(e.clientX);
    });

    bar.addEventListener('pointermove', (e) => {
      if (scrubbing) scrubToClientX(e.clientX);
    });

    bar.addEventListener('pointerup', () => {
      scrubbing = false;
    });
  }

  function init() {
    canvas = $('match-canvas');
    ctx = canvas.getContext('2d');

    $('btn-match-pause').addEventListener('click', togglePauseOrReplay);

    $$('#match-view-toggle .view-mode-btn').forEach((btn) => {
      btn.addEventListener('click', () => {
        viewMode = btn.dataset.view;
        $$('#match-view-toggle .view-mode-btn').forEach((b) => {
          b.classList.toggle('active', b.dataset.view === viewMode);
        });
        if (matchState) drawFrame();
      });
    });

    $('btn-match-exit').addEventListener('click', () => {
      if (!state.isDemoMatch && matchState && matchState.simTime > 0 && matchState.simTime < MATCH_DURATION) {
        if (!window.confirm('Прервать текущий матч и вернуться на главный экран?')) return;
      }
      stop();
      App.Router.showScreen('home');
    });

    $('btn-match-editor').addEventListener('click', () => {
      if (state.isDemoMatch) return;
      if (matchState && matchState.simTime > 0 && matchState.simTime < MATCH_DURATION) {
        if (!window.confirm('Прервать текущий матч и перейти в редактор команды?')) return;
      }
      stop();
      App.EditorScreen.openTeam(matchSelection.myTeamId, matchSelection.myTacticId);
    });

    const statsHdr = document.querySelector('#sec-match-stats .match-sidebar-header');
    if (statsHdr) {
      statsHdr.addEventListener('click', () => {
        $('sec-match-stats').classList.toggle('open');
      });
    }

    initTimelineScrubbing();
  }

  App.MatchScreen = {
    init,
    start,
    stop,
    resize,
    togglePauseOrReplay,
    scrubByDelta,
  };
})(window.YNWA = window.YNWA || {});

