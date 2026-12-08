/* Shared UI helpers: DOM queries, escaping, template cards, help modal, instant tooltip */
(function (App) {
  'use strict';

  const { GRID_COLS, GRID_ROWS, TEMPLATES, HELP_CONTENT } = App.Config;
  const { clamp, makeFormation } = App.Model;

  const $ = (id) => document.getElementById(id);
  const $$ = (selector, root = document) => Array.from(root.querySelectorAll(selector));

  let cachedMonoFont = null;

  function getMonoFont() {
    if (!cachedMonoFont) {
      cachedMonoFont = getComputedStyle(document.body).getPropertyValue('--font-mono').trim() || 'monospace';
    }
    return cachedMonoFont;
  }

  function escapeHtml(text) {
    return String(text)
      .replace(/&/g, '&amp;')
      .replace(/</g, '&lt;')
      .replace(/>/g, '&gt;')
      .replace(/"/g, '&quot;');
  }

  function buildMiniFormationSvg(preset) {
    const players = makeFormation(preset);
    const w = 48;
    const h = 64;
    const pad = 4;
    const fw = w - pad * 2;
    const fh = h - pad * 2;
    const dots = players.map((p) => {
      const cx = (pad + ((p.base.c - 0.5) / GRID_COLS) * fw).toFixed(1);
      const cy = (pad + ((GRID_ROWS - p.base.r + 0.5) / GRID_ROWS) * fh).toFixed(1);
      const fill = p.num === 1 ? '#38bdf8' : '#34d399';
      return `<circle cx="${cx}" cy="${cy}" r="2.1" fill="${fill}"/>`;
    }).join('');

    return `<svg class="template-mini-pitch" viewBox="0 0 ${w} ${h}" aria-hidden="true">
      <rect x="${pad}" y="${pad}" width="${fw}" height="${fh}" rx="2" fill="#0c1714" stroke="rgba(16,185,129,0.38)" stroke-width="1"/>
      <line x1="${pad}" y1="${h / 2}" x2="${w - pad}" y2="${h / 2}" stroke="rgba(16,185,129,0.22)" stroke-width="1"/>
      <circle cx="${w / 2}" cy="${h / 2}" r="6" fill="none" stroke="rgba(16,185,129,0.22)" stroke-width="1"/>
      ${dots}
    </svg>`;
  }

  function renderTemplateCards(containerId, selectedId, onSelect) {
    const grid = $(containerId);
    grid.innerHTML = '';
    TEMPLATES.forEach((tpl) => {
      const card = document.createElement('div');
      card.className = 'template-card' + (tpl.id === selectedId ? ' selected' : '');
      card.innerHTML = `
        ${buildMiniFormationSvg(tpl.preset)}
        <div class="template-card-text">
          <div class="template-name">${escapeHtml(tpl.name)}</div>
          <div class="template-desc">${escapeHtml(tpl.desc)}</div>
        </div>
      `;
      card.addEventListener('click', () => onSelect(tpl.id));
      grid.appendChild(card);
    });
  }

  /* Contextual help modal */
  function openHelpModal(topic) {
    const info = HELP_CONTENT[topic];
    if (!info) return;
    $('help-modal-title').textContent = info.title;
    $('help-modal-body').innerHTML = info.html;
    $('modal-help').classList.add('open');
  }

  function closeHelpModal() {
    $('modal-help').classList.remove('open');
  }

  function initHelpModal() {
    $$('.help-btn').forEach((btn) => {
      btn.addEventListener('click', (e) => {
        e.stopPropagation(); // Do not toggle accordion when clicking "?"
        openHelpModal(btn.dataset.help);
      });
    });

    $('btn-close-help-modal').addEventListener('click', closeHelpModal);
    $('btn-ok-help-modal').addEventListener('click', closeHelpModal);
    $('modal-help').addEventListener('click', (e) => {
      if (e.target.id === 'modal-help') closeHelpModal();
    });
  }

  /* Instant custom tooltip (0ms delay, immune to overflow clipping) */
  function initTooltip() {
    const tooltipEl = $('ui-tooltip');
    let activeTarget = null;

    function show(target) {
      if (!tooltipEl || !target) return;
      const text = target.dataset.tooltip;
      if (!text) return;
      const code = target.dataset.tooltipCode;
      tooltipEl.innerHTML = code
        ? `${escapeHtml(text)}<span class="tt-code">${escapeHtml(code)}</span>`
        : escapeHtml(text);

      tooltipEl.classList.add('visible');
      const rect = target.getBoundingClientRect();
      const tipRect = tooltipEl.getBoundingClientRect();
      const pad = 8;

      let left;
      let top;
      if (target.closest('.icon-strip')) {
        left = rect.right + 8;
        top = rect.top + (rect.height - tipRect.height) / 2;
        if (left + tipRect.width > window.innerWidth - pad) {
          left = rect.left - tipRect.width - 8;
        }
      } else {
        left = rect.left + (rect.width - tipRect.width) / 2;
        top = rect.bottom + 8;
        if (top + tipRect.height > window.innerHeight - pad) {
          top = rect.top - tipRect.height - 8;
        }
      }

      tooltipEl.style.left = `${Math.round(clamp(left, pad, window.innerWidth - tipRect.width - pad))}px`;
      tooltipEl.style.top = `${Math.round(clamp(top, pad, window.innerHeight - tipRect.height - pad))}px`;
    }

    function hide() {
      activeTarget = null;
      if (tooltipEl) tooltipEl.classList.remove('visible');
    }

    document.addEventListener('pointerover', (e) => {
      const target = e.target.closest('[data-tooltip]');
      if (!target) return;
      activeTarget = target;
      show(target);
    });

    document.addEventListener('pointerout', (e) => {
      if (!activeTarget) return;
      const next = e.relatedTarget ? e.relatedTarget.closest('[data-tooltip]') : null;
      if (next !== activeTarget) hide();
    });

    document.addEventListener('pointerdown', hide);
  }

  App.UI = {
    $,
    $$,
    getMonoFont,
    escapeHtml,
    buildMiniFormationSvg,
    renderTemplateCards,
    openHelpModal,
    closeHelpModal,
    initHelpModal,
    initTooltip,
  };
})(window.YNWA = window.YNWA || {});

