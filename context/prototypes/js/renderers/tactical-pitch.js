/* Editor 2D Tactical Pitch (26x40 discrete grid, drag-and-drop markers, resizable pane) */
(function (App) {
  'use strict';

  const { GRID_COLS, GRID_ROWS, PITCH_MODES } = App.Config;
  const { clamp, colToLetter } = App.Model;
  const { state, getActiveVersion } = App.State;
  const { $, getMonoFont } = App.UI;

  let canvas = null;
  let ctx = null;
  let pitchPane = null;
  let metrics = { padL: 24, padR: 12, padT: 18, padB: 18, cell: 10, w: 296, h: 436, dpr: 1 };
  let dragTarget = null;
  let manualPaneWidth = false;
  let callbacks = {
    onSelectPlayer: () => {},
    onPositionChange: () => {},
    onHoverChange: () => {},
  };

  function cellToPx(c, r) {
    // r = 1 at bottom (own goal), r = 40 at top (opponent goal)
    const { padL, padT, cell } = metrics;
    return {
      x: padL + (c - 0.5) * cell,
      y: padT + (GRID_ROWS - r + 0.5) * cell,
    };
  }

  function pxToCell(x, y) {
    const { padL, padT, cell } = metrics;
    const c = clamp(Math.floor((x - padL) / cell) + 1, 1, GRID_COLS);
    const r = clamp(GRID_ROWS - Math.floor((y - padT) / cell), 1, GRID_ROWS);
    return { c, r };
  }

  // Crisp vector square marker with subtle tech corner radius
  function drawSquareBadge(targetCtx, cx, cy, r, radius, fill, stroke, lineWidth = 1.5, dash = null) {
    const x = cx - r;
    const y = cy - r;
    const size = r * 2;
    const cr = Math.min(radius, r * 0.45);

    targetCtx.save();
    targetCtx.beginPath();
    targetCtx.roundRect(x, y, size, size, cr);
    targetCtx.fillStyle = fill;
    targetCtx.fill();
    if (stroke) {
      targetCtx.lineWidth = lineWidth;
      if (dash) targetCtx.setLineDash(dash);
      targetCtx.strokeStyle = stroke;
      targetCtx.stroke();
      targetCtx.setLineDash([]);
    }
    targetCtx.restore();
  }

  function drawArrow(x1, y1, x2, y2, color, width) {
    const dx = x2 - x1;
    const dy = y2 - y1;
    const len = Math.hypot(dx, dy);
    if (len < 4) return;
    const angle = Math.atan2(dy, dx);
    const head = Math.min(9, len * 0.35);

    ctx.save();
    ctx.strokeStyle = color;
    ctx.fillStyle = color;
    ctx.lineWidth = width;
    ctx.beginPath();
    ctx.moveTo(x1, y1);
    ctx.lineTo(x2, y2);
    ctx.stroke();

    ctx.beginPath();
    ctx.moveTo(x2, y2);
    ctx.lineTo(x2 - head * Math.cos(angle - 0.45), y2 - head * Math.sin(angle - 0.45));
    ctx.lineTo(x2 - head * Math.cos(angle + 0.45), y2 - head * Math.sin(angle + 0.45));
    ctx.closePath();
    ctx.fill();
    ctx.restore();
  }

  function drawMarker(x, y, r, label, fill, stroke, textColor, fontSize, dash = null) {
    ctx.save();
    drawSquareBadge(ctx, x, y, r, 3, fill, stroke, 1.5, dash);

    ctx.fillStyle = textColor;
    ctx.font = `700 ${fontSize}px ${getMonoFont()}`;
    ctx.textAlign = 'center';
    ctx.textBaseline = 'middle';
    ctx.fillText(label, x, y + 0.5);
    ctx.restore();
  }

  function drawErrorDot(x, y, rad) {
    ctx.save();
    ctx.beginPath();
    ctx.roundRect(x + rad - 4, y - rad - 3, 7, 7, 2);
    ctx.fillStyle = '#f87171';
    ctx.fill();
    ctx.strokeStyle = '#0a0e13';
    ctx.lineWidth = 1;
    ctx.stroke();
    ctx.restore();
  }

  function drawGridAndMarkings() {
    const { padL, padT, cell, w, h } = metrics;
    const fieldW = cell * GRID_COLS;
    const fieldH = cell * GRID_ROWS;
    const monoFont = getMonoFont();

    ctx.clearRect(0, 0, w, h);

    // Outer coordinate gutter blends into canvas background
    ctx.fillStyle = '#0a0e13';
    ctx.fillRect(0, 0, w, h);

    // Pitch terminal background
    ctx.fillStyle = '#0c1714';
    ctx.fillRect(padL, padT, fieldW, fieldH);

    // Hovered column/row crosshair + exact cell highlight
    if (state.hoverCell) {
      const hx = padL + (state.hoverCell.c - 1) * cell;
      const hy = padT + (GRID_ROWS - state.hoverCell.r) * cell;
      ctx.fillStyle = 'rgba(16, 185, 129, 0.08)';
      ctx.fillRect(hx, padT, cell, fieldH);
      ctx.fillRect(padL, hy, fieldW, cell);

      ctx.fillStyle = 'rgba(16, 185, 129, 0.22)';
      ctx.fillRect(hx, hy, cell, cell);
    }

    // Discrete 26x40 grid
    ctx.strokeStyle = 'rgba(16, 185, 129, 0.09)';
    ctx.lineWidth = 1;
    ctx.beginPath();
    for (let c = 0; c <= GRID_COLS; c++) {
      const x = padL + c * cell + 0.5;
      ctx.moveTo(x, padT);
      ctx.lineTo(x, padT + fieldH);
    }
    for (let r = 0; r <= GRID_ROWS; r++) {
      const y = padT + r * cell + 0.5;
      ctx.moveTo(padL, y);
      ctx.lineTo(padL + fieldW, y);
    }
    ctx.stroke();

    // Axis labels: columns A..Z (top & bottom) and rows 1..40 (left)
    const labelSize = Math.max(8, Math.min(10, Math.floor(cell * 0.72)));
    ctx.textAlign = 'center';
    ctx.textBaseline = 'middle';

    for (let c = 1; c <= GRID_COLS; c++) {
      const isHoverCol = state.hoverCell && state.hoverCell.c === c;
      const x = padL + (c - 0.5) * cell;
      ctx.font = `${isHoverCol ? '700' : '400'} ${labelSize}px ${monoFont}`;
      ctx.fillStyle = isHoverCol ? '#34d399' : 'rgba(138, 160, 181, 0.55)';
      const letter = colToLetter(c);
      ctx.fillText(letter, x, padT * 0.5);
      ctx.fillText(letter, x, padT + fieldH + (h - padT - fieldH) * 0.55);
    }

    const rowStep = cell >= 11 ? 1 : 2;
    ctx.textAlign = 'right';
    for (let r = 1; r <= GRID_ROWS; r++) {
      const isHoverRow = state.hoverCell && state.hoverCell.r === r;
      if (!isHoverRow && r % rowStep !== 0 && r !== 1 && r !== GRID_ROWS) continue;
      if (!isHoverRow && rowStep > 1 && state.hoverCell && Math.abs(state.hoverCell.r - r) === 1) continue;
      const y = padT + (GRID_ROWS - r + 0.5) * cell;
      ctx.font = `${isHoverRow ? '700' : '400'} ${labelSize}px ${monoFont}`;
      ctx.fillStyle = isHoverRow ? '#34d399' : 'rgba(138, 160, 181, 0.55)';
      ctx.fillText(String(r), padL - 5, y + 0.5);
    }

    // Regulation pitch markings (clean vector lines)
    ctx.imageSmoothingEnabled = true;
    ctx.strokeStyle = 'rgba(16, 185, 129, 0.42)';
    ctx.lineWidth = 1.5;
    ctx.strokeRect(padL, padT, fieldW, fieldH);

    const midY = padT + fieldH / 2;
    const midX = padL + fieldW / 2;
    ctx.beginPath();
    ctx.moveTo(padL, midY);
    ctx.lineTo(padL + fieldW, midY);
    ctx.stroke();

    ctx.beginPath();
    ctx.arc(midX, midY, cell * 3.5, 0, Math.PI * 2);
    ctx.stroke();

    const penW = cell * 14;
    const penH = cell * 6;
    ctx.strokeRect(midX - penW / 2, padT, penW, penH);
    ctx.strokeRect(midX - penW / 2, padT + fieldH - penH, penW, penH);

    const goalW = cell * 4;
    ctx.strokeStyle = 'rgba(16, 185, 129, 0.7)';
    ctx.strokeRect(midX - goalW / 2, padT - 4, goalW, 4);
    ctx.strokeRect(midX - goalW / 2, padT + fieldH, goalW, 4);
  }

  function drawPairModeMarkers(orderedPlayers, errorPlayers, mode, rBase, rGhost) {
    const isAtk = mode.tone === 'attack';
    const palette = isAtk
      ? {
          arrowSel: 'rgba(56, 189, 248, 0.9)',
          arrowDim: 'rgba(56, 189, 248, 0.28)',
          ghostFillSel: 'rgba(56, 189, 248, 0.34)',
          ghostFillDim: 'rgba(56, 189, 248, 0.14)',
          ghostStrokeSel: 'rgba(56, 189, 248, 0.92)',
          ghostStrokeDim: 'rgba(56, 189, 248, 0.48)',
          ghostTextSel: '#e0f2fe',
          ghostTextDim: 'rgba(186, 230, 253, 0.78)',
          ghostDash: null,
        }
      : {
          arrowSel: 'rgba(245, 158, 11, 0.88)',
          arrowDim: 'rgba(245, 158, 11, 0.26)',
          ghostFillSel: 'rgba(245, 158, 11, 0.30)',
          ghostFillDim: 'rgba(245, 158, 11, 0.12)',
          ghostStrokeSel: 'rgba(245, 158, 11, 0.90)',
          ghostStrokeDim: 'rgba(245, 158, 11, 0.45)',
          ghostTextSel: '#fef3c7',
          ghostTextDim: 'rgba(253, 230, 138, 0.74)',
          ghostDash: [2.5, 2],
        };

    // Layer 1: displacement arrows & shifted markers
    orderedPlayers.forEach((p) => {
      const isSel = p.num === state.selectedPlayerNum;
      const bp = cellToPx(p[mode.baseKey].c, p[mode.baseKey].r);
      const sp = cellToPx(p[mode.shiftKey].c, p[mode.shiftKey].r);

      drawArrow(bp.x, bp.y, sp.x, sp.y, isSel ? palette.arrowSel : palette.arrowDim, isSel ? 2.2 : 1.3);
      drawMarker(
        sp.x, sp.y, rGhost, String(p.num),
        isSel ? palette.ghostFillSel : palette.ghostFillDim,
        isSel ? palette.ghostStrokeSel : palette.ghostStrokeDim,
        isSel ? palette.ghostTextSel : palette.ghostTextDim,
        9,
        palette.ghostDash
      );
    });

    // Layer 2: base player markers
    orderedPlayers.forEach((p) => {
      const isSel = p.num === state.selectedPlayerNum;
      const hasErr = errorPlayers.has(p.num);
      const bp = cellToPx(p[mode.baseKey].c, p[mode.baseKey].r);
      const rad = isSel ? rBase * 1.32 : rBase;

      if (isSel) {
        drawSquareBadge(ctx, bp.x, bp.y, rad + 4, 4, 'rgba(16, 185, 129, 0.22)', null);
      }
      drawMarker(
        bp.x, bp.y, rad, String(p.num),
        isSel ? '#10b981' : (p.num === 1 ? '#1e3a5f' : '#133128'),
        hasErr ? '#f87171' : (isSel ? '#a7f3d0' : '#34d399'),
        isSel ? '#07140f' : '#e2eaf2',
        isSel ? 12 : 10
      );
      if (hasErr) drawErrorDot(bp.x, bp.y, rad);
    });
  }

  function drawSingleModeMarkers(orderedPlayers, errorPlayers, mode, rBase) {
    const isAtk = mode.tone === 'attack';
    orderedPlayers.forEach((p) => {
      const isSel = p.num === state.selectedPlayerNum;
      const hasErr = errorPlayers.has(p.num);
      const pt = cellToPx(p[mode.key].c, p[mode.key].r);
      const rad = isSel ? rBase * 1.3 : rBase;

      if (isSel) {
        drawSquareBadge(ctx, pt.x, pt.y, rad + 4, 4, isAtk ? 'rgba(16, 185, 129, 0.22)' : 'rgba(56, 189, 248, 0.22)', null);
      }
      drawMarker(
        pt.x, pt.y, rad, String(p.num),
        isSel ? (isAtk ? '#10b981' : '#0284c7') : (isAtk ? '#133128' : '#0f2744'),
        hasErr ? '#f87171' : (isAtk ? '#34d399' : '#38bdf8'),
        isSel ? (isAtk ? '#07140f' : '#e0f2fe') : '#e2eaf2',
        isSel ? 12 : 10
      );
      if (hasErr) drawErrorDot(pt.x, pt.y, rad);
    });
  }

  function draw() {
    if (!ctx || !metrics.cell) return;
    drawGridAndMarkings();

    const version = getActiveVersion();
    const errorPlayers = new Set(version.errors.filter((e) => e.player).map((e) => e.player));
    const rBase = Math.max(8, metrics.cell * 0.72);
    const rGhost = Math.max(6, metrics.cell * 0.54);

    // Draw selected player last so it renders on top
    const orderedPlayers = [
      ...version.players.filter((p) => p.num !== state.selectedPlayerNum),
      ...version.players.filter((p) => p.num === state.selectedPlayerNum),
    ];

    const mode = PITCH_MODES[state.pitchMode] || PITCH_MODES.base_attack;
    if (mode.kind === 'pair') {
      drawPairModeMarkers(orderedPlayers, errorPlayers, mode, rBase, rGhost);
    } else {
      drawSingleModeMarkers(orderedPlayers, errorPlayers, mode, rBase);
    }
  }

  function hitTest(mx, my) {
    const version = getActiveVersion();
    const rHit = Math.max(12, metrics.cell * 0.95);
    const players = [
      ...version.players.filter((p) => p.num === state.selectedPlayerNum),
      ...version.players.filter((p) => p.num !== state.selectedPlayerNum),
    ];

    const mode = PITCH_MODES[state.pitchMode] || PITCH_MODES.base_attack;
    if (mode.kind === 'pair') {
      for (const p of players) {
        const pt = cellToPx(p[mode.baseKey].c, p[mode.baseKey].r);
        if (Math.hypot(mx - pt.x, my - pt.y) <= rHit) return { playerNum: p.num, field: mode.baseKey };
      }
      for (const p of players) {
        const sp = cellToPx(p[mode.shiftKey].c, p[mode.shiftKey].r);
        if (Math.hypot(mx - sp.x, my - sp.y) <= rHit) return { playerNum: p.num, field: mode.shiftKey };
      }
    } else {
      for (const p of players) {
        const pt = cellToPx(p[mode.key].c, p[mode.key].r);
        if (Math.hypot(mx - pt.x, my - pt.y) <= rHit) return { playerNum: p.num, field: mode.key };
      }
    }
    return null;
  }

  function resize() {
    if (!canvas) return;
    const wrap = canvas.parentElement;
    const workspace = document.querySelector('.editor-workspace');
    if (!wrap || !workspace || wrap.clientHeight === 0) return;

    const padL = 26;
    const padR = 12;
    const padT = 20;
    const padB = 20;
    const availH = Math.max(300, wrap.clientHeight - 4);

    if (!manualPaneWidth && pitchPane) {
      const wsW = workspace.clientWidth;
      const maxPaneW = Math.floor(wsW * 0.44);
      const cellByH = Math.floor((availH - padT - padB) / GRID_ROWS);
      const idealPaneW = clamp(cellByH * GRID_COLS + padL + padR + 32, 290, maxPaneW);
      pitchPane.style.width = `${idealPaneW}px`;
    }

    const availW = Math.max(220, wrap.clientWidth - 4);
    const cell = Math.floor(Math.min((availW - padL - padR) / GRID_COLS, (availH - padT - padB) / GRID_ROWS));
    if (cell <= 0) return;

    const w = cell * GRID_COLS + padL + padR;
    const h = cell * GRID_ROWS + padT + padB;
    const dpr = window.devicePixelRatio || 1;

    metrics = { padL, padR, padT, padB, cell, w, h, dpr };
    canvas.style.width = `${w}px`;
    canvas.style.height = `${h}px`;
    canvas.width = Math.round(w * dpr);
    canvas.height = Math.round(h * dpr);
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    draw();
  }

  function initSquadSplitter() {
    const splitter = $('squad-splitter');
    if (!splitter) return;
    let splitting = false;

    splitter.addEventListener('pointerdown', (e) => {
      splitting = true;
      manualPaneWidth = true;
      splitter.classList.add('dragging');
      splitter.setPointerCapture(e.pointerId);
    });

    splitter.addEventListener('pointermove', (e) => {
      if (!splitting || !pitchPane) return;
      const workspace = document.querySelector('.editor-workspace');
      const wsRect = workspace.getBoundingClientRect();
      const stripEl = $('pitch-mode-strip');
      const stripW = stripEl ? stripEl.offsetWidth : 122;
      const newW = clamp(e.clientX - wsRect.left - stripW, 280, wsRect.width * 0.56);
      pitchPane.style.width = `${Math.round(newW)}px`;
      resize();
    });

    splitter.addEventListener('pointerup', () => {
      splitting = false;
      splitter.classList.remove('dragging');
    });
  }

  function init(opts) {
    callbacks = { ...callbacks, ...opts };
    canvas = $('tactical-canvas');
    ctx = canvas.getContext('2d');
    pitchPane = $('squad-pitch-pane');
    initSquadSplitter();

    canvas.addEventListener('pointerdown', (e) => {
      const rect = canvas.getBoundingClientRect();
      const hit = hitTest(e.clientX - rect.left, e.clientY - rect.top);
      if (hit) {
        dragTarget = hit;
        state.selectedPlayerNum = hit.playerNum;
        canvas.setPointerCapture(e.pointerId);
        callbacks.onSelectPlayer(hit.playerNum);
      }
    });

    canvas.addEventListener('pointermove', (e) => {
      const rect = canvas.getBoundingClientRect();
      const cell = pxToCell(e.clientX - rect.left, e.clientY - rect.top);
      state.hoverCell = cell;
      callbacks.onHoverChange();

      if (dragTarget) {
        const player = getActiveVersion().players.find((p) => p.num === dragTarget.playerNum);
        if (player) {
          const cur = player[dragTarget.field];
          if (cur.c !== cell.c || cur.r !== cell.r) {
            player[dragTarget.field] = { c: cell.c, r: cell.r };
            callbacks.onPositionChange();
          }
        }
      }
      draw();
    });

    canvas.addEventListener('pointerup', () => {
      dragTarget = null;
    });

    canvas.addEventListener('pointerleave', () => {
      if (!dragTarget) {
        state.hoverCell = null;
        callbacks.onHoverChange();
        draw();
      }
    });
  }

  App.TacticalPitch = { init, resize, draw };

  /* Read-only Mini-Pitch player selector on the Code tab */
  const MiniPitch = (() => {
    let miniCanvas = null;
    let miniCtx = null;
    let miniMetrics = { pad: 8, w: 140, h: 204, cell: 4.5, dpr: 1 };
    let onSelect = () => {};

    function miniCellToPx(c, r) {
      const { pad, cell } = miniMetrics;
      return {
        x: pad + (c - 0.5) * cell,
        y: pad + (GRID_ROWS - r + 0.5) * cell,
      };
    }

    function drawMini() {
      if (!miniCtx || !miniMetrics.cell) return;
      const { pad, cell, w, h } = miniMetrics;
      const fieldW = cell * GRID_COLS;
      const fieldH = cell * GRID_ROWS;
      const monoFont = getMonoFont();

      miniCtx.imageSmoothingEnabled = true;
      miniCtx.clearRect(0, 0, w, h);
      miniCtx.fillStyle = '#0c1714';
      miniCtx.fillRect(pad, pad, fieldW, fieldH);

      // Clean vector pitch markings
      miniCtx.strokeStyle = 'rgba(16, 185, 129, 0.38)';
      miniCtx.lineWidth = 1;
      miniCtx.strokeRect(pad + 0.5, pad + 0.5, fieldW - 1, fieldH - 1);

      const midX = pad + fieldW / 2;
      const midY = pad + fieldH / 2;
      miniCtx.beginPath();
      miniCtx.moveTo(pad, midY);
      miniCtx.lineTo(pad + fieldW, midY);
      miniCtx.stroke();

      miniCtx.beginPath();
      miniCtx.arc(midX, midY, cell * 3.5, 0, Math.PI * 2);
      miniCtx.stroke();

      const penW = cell * 14;
      const penH = cell * 6;
      miniCtx.strokeRect(midX - penW / 2, pad, penW, penH);
      miniCtx.strokeRect(midX - penW / 2, pad + fieldH - penH, penW, penH);

      const version = getActiveVersion();
      if (!version) return;
      const errorPlayers = new Set(version.errors.filter((e) => e.player).map((e) => e.player));
      const ordered = [
        ...version.players.filter((p) => p.num !== state.selectedPlayerNum),
        ...version.players.filter((p) => p.num === state.selectedPlayerNum),
      ];

      const rBase = Math.max(6, cell * 1.4);
      ordered.forEach((p) => {
        const isSel = p.num === state.selectedPlayerNum;
        const hasErr = errorPlayers.has(p.num);
        const pt = miniCellToPx(p.base.c, p.base.r);
        const rad = isSel ? rBase * 1.26 : rBase;

        if (isSel) {
          drawSquareBadge(miniCtx, pt.x, pt.y, rad + 2.5, 3, 'rgba(16, 185, 129, 0.28)', null);
        }

        drawSquareBadge(
          miniCtx,
          pt.x,
          pt.y,
          rad,
          2,
          isSel ? '#10b981' : (p.num === 1 ? '#1e3a5f' : '#133128'),
          hasErr ? '#f87171' : (isSel ? '#a7f3d0' : '#34d399'),
          1.25
        );

        miniCtx.fillStyle = isSel ? '#07140f' : '#e2eaf2';
        miniCtx.font = `700 ${isSel ? 10 : 8.5}px ${monoFont}`;
        miniCtx.textAlign = 'center';
        miniCtx.textBaseline = 'middle';
        miniCtx.fillText(String(p.num), pt.x, pt.y + 0.5);

        if (hasErr) {
          miniCtx.fillStyle = '#f87171';
          miniCtx.fillRect(pt.x + rad - 2.5, pt.y - rad - 2, 4.5, 4.5);
        }
      });
    }

    function resizeMini() {
      if (!miniCanvas) return;
      const wrap = miniCanvas.parentElement;
      if (!wrap || wrap.clientWidth === 0 || wrap.clientHeight === 0) return;

      const pad = 8;
      const availW = Math.max(100, wrap.clientWidth - 4);
      const availH = Math.max(140, wrap.clientHeight - 4);
      const cell = Math.min((availW - pad * 2) / GRID_COLS, (availH - pad * 2) / GRID_ROWS);
      if (cell <= 0) return;

      const w = Math.round(cell * GRID_COLS + pad * 2);
      const h = Math.round(cell * GRID_ROWS + pad * 2);
      const dpr = window.devicePixelRatio || 1;

      miniMetrics = { pad, cell, w, h, dpr };
      miniCanvas.style.width = `${w}px`;
      miniCanvas.style.height = `${h}px`;
      miniCanvas.width = Math.round(w * dpr);
      miniCanvas.height = Math.round(h * dpr);
      miniCtx.setTransform(dpr, 0, 0, dpr, 0, 0);
      drawMini();
    }

    function initMini({ onSelectPlayer } = {}) {
      if (onSelectPlayer) onSelect = onSelectPlayer;
      miniCanvas = $('code-mini-pitch');
      if (!miniCanvas) return;
      miniCtx = miniCanvas.getContext('2d');

      miniCanvas.addEventListener('pointerdown', (e) => {
        const version = getActiveVersion();
        if (!version) return;
        const rect = miniCanvas.getBoundingClientRect();
        const mx = e.clientX - rect.left;
        const my = e.clientY - rect.top;
        const rHit = Math.max(11, miniMetrics.cell * 2.1);

        let best = null;
        let bestDist = Infinity;
        version.players.forEach((p) => {
          const pt = miniCellToPx(p.base.c, p.base.r);
          const d = Math.hypot(mx - pt.x, my - pt.y);
          if (d <= rHit && d < bestDist) {
            best = p;
            bestDist = d;
          }
        });
        if (best) {
          state.selectedPlayerNum = best.num;
          onSelect(best.num);
        }
      });
    }

    return { init: initMini, resize: resizeMini, draw: drawMini };
  })();

  App.MiniPitch = MiniPitch;
})(window.YNWA = window.YNWA || {});

