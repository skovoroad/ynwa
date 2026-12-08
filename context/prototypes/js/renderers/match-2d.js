/* Match 2D Tactical Pitch Renderer (horizontal 40x26 grid with pixel-art runners) */
(function (App) {
  'use strict';

  const { GRID_COLS, GRID_ROWS } = App.Config;
  const { colToLetter } = App.Model;
  const { getMonoFont } = App.UI;
  const { computeEntities, drawPixelRunner, drawPixelBall } = App.MatchSprites;

  function draw(ctx, size, matchState) {
    const { w, h } = size;
    const padL = 24;
    const padR = 24;
    const padT = 22;
    const padB = 22;
    const fw = w - padL - padR;
    const fh = h - padT - padB;
    const cellX = fw / GRID_ROWS; // 40 rows along horizontal length (1..40)
    const cellY = fh / GRID_COLS; // 26 columns along vertical width (A..Z)
    const cellSize = Math.min(cellX, cellY);
    const t = matchState.playTime;
    const monoFont = getMonoFont();

    ctx.imageSmoothingEnabled = false;
    ctx.clearRect(0, 0, w, h);

    // Mowed evening stadium grass stripes
    const stripes = 10;
    const sw = fw / stripes;
    for (let i = 0; i < stripes; i++) {
      ctx.fillStyle = i % 2 === 0 ? '#316e2e' : '#397c35';
      ctx.fillRect(Math.floor(padL + i * sw), padT, Math.ceil(sw), fh);
    }

    // Subtle 40x26 tactical grid overlay
    ctx.strokeStyle = 'rgba(255, 255, 255, 0.08)';
    ctx.lineWidth = 1;
    ctx.beginPath();
    for (let r = 0; r <= GRID_ROWS; r++) {
      const x = Math.round(padL + r * cellX) + 0.5;
      ctx.moveTo(x, padT);
      ctx.lineTo(x, padT + fh);
    }
    for (let c = 0; c <= GRID_COLS; c++) {
      const y = Math.round(padT + c * cellY) + 0.5;
      ctx.moveTo(padL, y);
      ctx.lineTo(padL + fw, y);
    }
    ctx.stroke();

    // Coordinate labels along pitch edges (1..40 top/bottom, A..Z left/right)
    const labelSize = Math.max(8, Math.min(10, Math.floor(cellSize * 0.72)));
    ctx.font = `400 ${labelSize}px ${monoFont}`;
    ctx.fillStyle = 'rgba(203, 226, 245, 0.7)';
    ctx.textAlign = 'center';
    ctx.textBaseline = 'middle';

    const rowStep = cellX >= 15 ? 1 : 2;
    for (let r = 1; r <= GRID_ROWS; r++) {
      if (r % rowStep !== 0 && r !== 1 && r !== GRID_ROWS) continue;
      const x = padL + (r - 0.5) * cellX;
      ctx.fillText(String(r), x, padT * 0.5);
      ctx.fillText(String(r), x, padT + fh + padB * 0.55);
    }

    const colStep = cellY >= 11 ? 1 : 2;
    for (let c = 1; c <= GRID_COLS; c++) {
      if (c % colStep !== 0 && c !== 1 && c !== GRID_COLS) continue;
      const y = padT + (c - 0.5) * cellY;
      const letter = colToLetter(c);
      ctx.fillText(letter, padL * 0.5, y + 0.5);
      ctx.fillText(letter, padL + fw + padR * 0.5, y + 0.5);
    }

    // Regulation pitch lines & goals
    ctx.strokeStyle = 'rgba(255, 255, 255, 0.9)';
    ctx.lineWidth = 2;
    ctx.strokeRect(padL, padT, fw, fh);

    const midX = padL + fw / 2;
    const midY = padT + fh / 2;
    ctx.beginPath();
    ctx.moveTo(midX, padT);
    ctx.lineTo(midX, padT + fh);
    ctx.stroke();

    ctx.beginPath();
    ctx.arc(midX, midY, fh * 0.14, 0, Math.PI * 2);
    ctx.stroke();

    const boxW = fw * 0.16;
    const boxH = fh * 0.56;
    ctx.strokeRect(padL, midY - boxH / 2, boxW, boxH);
    ctx.strokeRect(padL + fw - boxW, midY - boxH / 2, boxW, boxH);

    const goalH = fh * 0.18;
    ctx.fillStyle = 'rgba(255, 255, 255, 0.22)';
    ctx.fillRect(padL - 8, midY - goalH / 2, 8, goalH);
    ctx.fillRect(padL + fw, midY - goalH / 2, 8, goalH);
    ctx.strokeRect(padL - 8, midY - goalH / 2, 8, goalH);
    ctx.strokeRect(padL + fw, midY - goalH / 2, 8, goalH);

    // Players & ball
    const { ball, players } = computeEntities(matchState, t);
    const px = Math.max(1.5, Math.round((cellSize / 8) * 2) / 2);
    const strideFrame = Math.floor(t * 2.4) % 2;

    players.forEach((p) => {
      drawPixelRunner(ctx, padL + p.u * fw, padT + p.v * fh, p.shirtColor, p.num, p.phaseOffset, p.dir, px, strideFrame, monoFont);
    });

    const bR = Math.max(3.5, Math.round(cellSize * 0.25));
    drawPixelBall(ctx, padL + ball.u * fw, padT + ball.v * fh, bR, t);
  }

  App.MatchRenderer2D = { draw };
})(window.YNWA = window.YNWA || {});

