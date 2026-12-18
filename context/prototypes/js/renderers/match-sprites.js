/* Shared match kinematics and pixel-art entity sprites (used by both 2D and 3D renderers) */
(function (App) {
  'use strict';

  const { GRID_COLS, GRID_ROWS } = App.Config;
  const { clamp } = App.Model;

  // Snap coordinate to a pixel-art grid of size `step`
  function snapPx(v, step) {
    return Math.round(v / step) * step;
  }

  // Crisp stepped pixel line (Bresenham on a `step` grid)
  function drawPixelLine(ctx, x0, y0, x1, y1, step, color) {
    const s = Math.max(1, Math.round(step));
    let gx0 = Math.round(x0 / s);
    let gy0 = Math.round(y0 / s);
    const gx1 = Math.round(x1 / s);
    const gy1 = Math.round(y1 / s);
    const dx = Math.abs(gx1 - gx0);
    const dy = Math.abs(gy1 - gy0);
    const sx = gx0 < gx1 ? 1 : -1;
    const sy = gy0 < gy1 ? 1 : -1;
    let err = dx - dy;

    ctx.fillStyle = color;
    while (true) {
      ctx.fillRect(gx0 * s, gy0 * s, s, s);
      if (gx0 === gx1 && gy0 === gy1) break;
      const e2 = err * 2;
      if (e2 > -dy) { err -= dy; gx0 += sx; }
      if (e2 < dx) { err += dx; gy0 += sy; }
    }
  }

  // Crisp stepped pixel ellipse/circle outline on a `step` grid
  function drawPixelEllipseOutline(ctx, cx, cy, rx, ry, step, color) {
    const s = Math.max(1, Math.round(step));
    const samples = Math.max(32, Math.ceil((Math.PI * (rx + ry)) / (s * 0.6)));
    const drawn = new Set();
    ctx.fillStyle = color;
    for (let i = 0; i < samples; i++) {
      const ang = (i / samples) * Math.PI * 2;
      const gx = Math.round((cx + Math.cos(ang) * rx) / s);
      const gy = Math.round((cy + Math.sin(ang) * ry) / s);
      const key = `${gx},${gy}`;
      if (!drawn.has(key)) {
        drawn.add(key);
        ctx.fillRect(gx * s, gy * s, s, s);
      }
    }
  }

  // Compute normalized (u, v) in [0..1] for the ball and all 22 players at time t
  function computeEntities(matchState, t) {
    const bu = 0.5 + 0.36 * Math.sin(t * 0.55) * Math.cos(t * 0.21);
    const bv = 0.5 + 0.32 * Math.sin(t * 0.78);
    const bvu = 0.36 * (
      0.55 * Math.cos(t * 0.55) * Math.cos(t * 0.21) -
      0.21 * Math.sin(t * 0.55) * Math.sin(t * 0.21)
    );

    const players = [];

    matchState.playersA.forEach((p) => {
      const baseU = (p.base.r - 0.5) / GRID_ROWS;
      const baseV = (p.base.c - 0.5) / GRID_COLS;
      const du = p.num === 1 ? 0 : Math.sin(t * 0.9 + p.num) * (1.1 / GRID_ROWS) + (bu - 0.5) * 0.18;
      const dv = p.num === 1 ? Math.sin(t * 1.1) * (0.7 / GRID_COLS) : Math.cos(t * 0.7 + p.num) * (0.9 / GRID_COLS);
      const vu = p.num === 1 ? 1 : (0.9 * Math.cos(t * 0.9 + p.num) * (1.1 / GRID_ROWS) + bvu * 0.18);
      players.push({
        u: clamp(baseU + du, 0.02, 0.98),
        v: clamp(baseV + dv, 0.04, 0.96),
        shirtColor: p.num === 1 ? '#eab308' : matchState.teamA.color,
        num: p.num,
        phaseOffset: p.num % 2,
        dir: vu >= 0 ? 1 : -1,
      });
    });

    matchState.playersB.forEach((p) => {
      const baseU = 1 - (p.base.r - 0.5) / GRID_ROWS;
      const baseV = 1 - (p.base.c - 0.5) / GRID_COLS;
      const du = p.num === 1 ? 0 : Math.cos(t * 0.85 + p.num) * (1.1 / GRID_ROWS) + (bu - 0.5) * 0.18;
      const dv = p.num === 1 ? Math.cos(t * 1.1) * (0.7 / GRID_COLS) : Math.sin(t * 0.75 + p.num) * (0.9 / GRID_COLS);
      const vu = p.num === 1 ? -1 : (-0.85 * Math.sin(t * 0.85 + p.num) * (1.1 / GRID_ROWS) + bvu * 0.18);
      players.push({
        u: clamp(baseU + du, 0.02, 0.98),
        v: clamp(baseV + dv, 0.04, 0.96),
        shirtColor: p.num === 1 ? '#10b981' : matchState.teamB.color,
        num: p.num,
        phaseOffset: (p.num + 1) % 2,
        dir: vu >= 0 ? 1 : -1,
      });
    });

    return { ball: { u: bu, v: bv }, players };
  }

  function drawPixelRunner(ctx, cx, cy, shirtColor, num, phaseOffset, dir, px, strideFrame, monoFont) {
    const ix = Math.round(cx);
    const iy = Math.round(cy);
    const step = (strideFrame + phaseOffset) % 2;
    const d = dir >= 0 ? 1 : -1;
    const pFont = Math.max(8, Math.min(11, Math.round(px * 4.2)));

    function pRect(lx, ly, lw, lh, color) {
      ctx.fillStyle = color;
      const rx = d === 1 ? ix + lx * px : ix - (lx + lw) * px;
      ctx.fillRect(Math.round(rx), Math.round(iy + ly * px), Math.round(lw * px), Math.round(lh * px));
    }

    // Pixelated ground shadow
    const shW = Math.max(2, Math.round(px * 4.2));
    const shH = Math.max(1, Math.round(px * 1.2));
    const shY = Math.round(iy + px * 4.0);
    ctx.fillStyle = 'rgba(6, 16, 34, 0.28)';
    ctx.fillRect(Math.round(ix - shW * 0.5), shY, shW, shH);
    ctx.fillRect(Math.round(ix - shW * 0.35), shY - Math.max(1, Math.round(px * 0.35)), Math.round(shW * 0.7), Math.max(1, Math.round(px * 0.4)));

    // Back leg
    if (step === 0) {
      pRect(-2.2, 2.1, 1.3, 2.0, '#d8a466');
      pRect(-2.4, 3.6, 1.6, 0.8, '#0f172a');
    } else {
      pRect(-0.6, 2.3, 1.3, 1.9, '#d8a466');
      pRect(-0.6, 3.7, 1.6, 0.8, '#0f172a');
    }

    // Torso & shorts
    pRect(-1.7, -2.0, 3.6, 3.5, '#061022');
    pRect(-1.3, -1.6, 2.8, 2.8, shirtColor);
    pRect(-1.5, 1.2, 3.0, 1.4, '#0f172a');

    // Front leg
    if (step === 0) {
      pRect(0.9, 2.2, 1.3, 1.9, '#f1c27d');
      pRect(1.0, 3.6, 1.8, 0.8, '#0f172a');
    } else {
      pRect(-1.6, 2.1, 1.3, 2.0, '#f1c27d');
      pRect(-1.4, 3.6, 1.7, 0.8, '#0f172a');
    }

    // Head
    pRect(-0.8, -4.8, 2.8, 2.8, '#061022');
    pRect(-0.4, -4.4, 2.0, 2.0, '#f1c27d');
    pRect(-0.6, -4.6, 1.8, 0.9, '#1e293b');
    pRect(-0.6, -3.9, 0.7, 1.1, '#1e293b');

    // Sleeve & forearm
    pRect(step === 0 ? 0.4 : -0.4, -1.0, 1.2, 1.2, shirtColor);
    pRect(step === 0 ? 1.1 : -0.7, -0.2, 1.0, 1.2, '#f1c27d');

    // Player number superscript
    const numX = Math.round(ix + px * 2.8);
    const numY = Math.round(iy - px * 4.8);
    ctx.font = `700 ${pFont}px ${monoFont}`;
    ctx.textAlign = 'left';
    ctx.textBaseline = 'middle';
    ctx.lineWidth = 2.2;
    ctx.lineJoin = 'round';
    ctx.strokeStyle = 'rgba(6, 16, 34, 0.9)';
    ctx.strokeText(String(num), numX, numY);
    ctx.fillStyle = 'rgba(248, 250, 252, 0.94)';
    ctx.fillText(String(num), numX, numY);
  }

  function drawPixelBall(ctx, bx, by, bR, t) {
    // 5x5 pixel-art soccer ball scaled to bR
    const p = Math.max(1.5, Math.round((bR / 2.6) * 2) / 2);
    const ix = Math.round(bx);
    const iy = Math.round(by);

    function bRect(gx, gy, gw, gh, color) {
      ctx.fillStyle = color;
      ctx.fillRect(
        Math.round(ix + gx * p),
        Math.round(iy + gy * p),
        Math.max(1, Math.round(gw * p)),
        Math.max(1, Math.round(gh * p))
      );
    }

    // Blocky pixel shadow under ball
    bRect(-2, 2.5, 4, 1, 'rgba(6, 16, 34, 0.42)');
    bRect(-1, 3.3, 2, 0.7, 'rgba(6, 16, 34, 0.28)');

    // Outer dark pixel outline (beveled 5x5 diamond-square)
    bRect(-1.5, -2.5, 3, 5, '#061022');
    bRect(-2.5, -1.5, 5, 3, '#061022');

    // White pixel core (3x3 + cross)
    bRect(-1.5, -1.5, 3, 3, '#ffffff');
    bRect(-0.5, -2.0, 1, 4, '#ffffff');
    bRect(-2.0, -0.5, 4, 1, '#ffffff');

    // Animated dark pixel panels (2-frame spin)
    const phase = Math.floor(t * 6) % 4;
    if (phase === 0) {
      bRect(-1.2, -1.2, 1.1, 1.1, '#0f172a');
      bRect(0.3, 0.3, 1.1, 1.1, '#0f172a');
    } else if (phase === 1) {
      bRect(0.2, -1.2, 1.1, 1.1, '#0f172a');
      bRect(-1.2, 0.3, 1.1, 1.1, '#0f172a');
    } else if (phase === 2) {
      bRect(-0.5, -0.5, 1.1, 1.1, '#0f172a');
      bRect(-1.5, 0.6, 0.9, 0.9, '#0f172a');
    } else {
      bRect(-0.5, -0.5, 1.1, 1.1, '#0f172a');
      bRect(0.6, -1.4, 0.9, 0.9, '#0f172a');
    }
  }

  App.MatchSprites = {
    snapPx,
    drawPixelLine,
    drawPixelEllipseOutline,
    computeEntities,
    drawPixelRunner,
    drawPixelBall,
  };
})(window.YNWA = window.YNWA || {});

