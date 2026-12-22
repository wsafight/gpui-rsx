const FOCUS_KEY = 'gpui-rsx-focus-mode';
const isZh = document.documentElement.lang.toLowerCase().startsWith('zh');

const mountProgressBar = () => {
  if (document.getElementById('rsx-reading-progress')) return;
  const track = document.createElement('div');
  track.id = 'rsx-reading-progress';
  track.setAttribute('aria-hidden', 'true');
  const fill = document.createElement('div');
  fill.id = 'rsx-reading-progress-fill';
  track.appendChild(fill);
  document.body.prepend(track);

  let rafId = 0;
  const render = () => {
    rafId = 0;
    const doc = document.documentElement;
    const max = doc.scrollHeight - window.innerHeight;
    const ratio = max > 0 ? Math.min(1, Math.max(0, window.scrollY / max)) : 0;
    fill.style.transform = `scaleX(${ratio})`;
  };
  const schedule = () => {
    if (!rafId) rafId = window.requestAnimationFrame(render);
  };
  window.addEventListener('scroll', schedule, { passive: true });
  window.addEventListener('resize', schedule, { passive: true });
  render();
};

const mountDock = () => {
  if (document.getElementById('rsx-float-dock')) return;
  const dock = document.createElement('div');
  dock.id = 'rsx-float-dock';

  const isDocArticle =
    !document.documentElement.hasAttribute('data-has-hero') &&
    !document.querySelector('.rsx-playground');

  if (isDocArticle) {
    const focusBtn = document.createElement('button');
    focusBtn.type = 'button';
    focusBtn.id = 'rsx-focus-toggle';
    focusBtn.className = 'rsx-dock-btn rsx-focus-btn';
    const labelEnter = isZh ? '专注阅读模式' : 'Focus reading mode';
    const labelExit = isZh ? '退出专注模式' : 'Exit focus mode';

    const applyFocus = (enabled: boolean) => {
      document.documentElement.dataset.focusMode = enabled ? 'true' : 'false';
      focusBtn.setAttribute('aria-pressed', String(enabled));
      focusBtn.title = enabled ? labelExit : labelEnter;
      focusBtn.setAttribute('aria-label', enabled ? labelExit : labelEnter);
      focusBtn.innerHTML = enabled
        ? '<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><polyline points="4 14 10 14 10 20"></polyline><polyline points="20 10 14 10 14 4"></polyline><line x1="14" y1="10" x2="21" y2="3"></line><line x1="3" y1="21" x2="10" y2="14"></line></svg>'
        : '<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><polyline points="15 3 21 3 21 9"></polyline><polyline points="9 21 3 21 3 15"></polyline><line x1="21" y1="3" x2="14" y2="10"></line><line x1="3" y1="21" x2="10" y2="14"></line></svg>';
    };

    let savedFocus = false;
    try {
      savedFocus = localStorage.getItem(FOCUS_KEY) === 'true';
    } catch {}
    applyFocus(savedFocus);

    focusBtn.addEventListener('click', () => {
      const next = document.documentElement.dataset.focusMode !== 'true';
      applyFocus(next);
      try {
        localStorage.setItem(FOCUS_KEY, String(next));
      } catch {}
    });

    dock.appendChild(focusBtn);
  }

  const topBtn = document.createElement('button');
  topBtn.type = 'button';
  topBtn.id = 'rsx-back-to-top';
  topBtn.className = 'rsx-dock-btn rsx-top-btn';
  const topLabel = isZh ? '回到顶部' : 'Back to top';
  topBtn.title = topLabel;
  topBtn.setAttribute('aria-label', topLabel);
  topBtn.innerHTML =
    '<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><polyline points="18 15 12 9 6 15"></polyline></svg>';

  let topRaf = 0;
  const syncTopVisibility = () => {
    topRaf = 0;
    topBtn.hidden = window.scrollY <= 360;
  };
  const scheduleTopSync = () => {
    if (!topRaf) topRaf = window.requestAnimationFrame(syncTopVisibility);
  };
  window.addEventListener('scroll', scheduleTopSync, { passive: true });
  syncTopVisibility();

  topBtn.addEventListener('click', () => {
    window.scrollTo({ top: 0 });
  });

  dock.appendChild(topBtn);
  document.body.appendChild(dock);
};

const mountLightbox = () => {
  if (document.getElementById('rsx-lightbox')) return;
  const overlay = document.createElement('dialog');
  overlay.id = 'rsx-lightbox';
  overlay.setAttribute('aria-label', isZh ? '图片放大预览' : 'Image preview');

  const closeBtn = document.createElement('button');
  closeBtn.type = 'button';
  closeBtn.className = 'rsx-lightbox-close';
  closeBtn.setAttribute('aria-label', isZh ? '关闭预览' : 'Close preview');
  closeBtn.textContent = '×';

  const figure = document.createElement('figure');
  figure.className = 'rsx-lightbox-figure';
  const img = document.createElement('img');
  const caption = document.createElement('figcaption');
  figure.append(img, caption);
  overlay.append(closeBtn, figure);
  document.body.appendChild(overlay);

  for (const image of document.querySelectorAll<HTMLImageElement>('.sl-markdown-content img:not(.no-lightbox)')) {
    if (image.closest('a, button')) continue;
    const button = document.createElement('button');
    button.type = 'button';
    button.className = 'zoom-image';
    button.dataset.lightboxSrc = image.src;
    button.dataset.lightboxAlt = image.alt;
    button.setAttribute('aria-label', `${isZh ? '放大查看截图' : 'Zoom screenshot'}: ${image.alt}`);
    image.replaceWith(button);
    button.appendChild(image);
  }

  const open = (src: string, alt: string) => {
    img.src = src;
    img.alt = alt || '';
    caption.textContent = alt || '';
    caption.hidden = !alt;
    overlay.showModal();
  };

  closeBtn.addEventListener('click', () => overlay.close());
  overlay.addEventListener('click', (event) => {
    if (event.target === overlay) overlay.close();
  });

  document.addEventListener('click', (event) => {
    const target = event.target;
    if (!(target instanceof Element)) return;

    const trigger = target.closest('[data-lightbox-src]');
    if (trigger instanceof HTMLElement) {
      event.preventDefault();
      event.stopPropagation();
      open(trigger.dataset.lightboxSrc || '', trigger.dataset.lightboxAlt || '');
    }
  });
};

const boot = () => {
  mountProgressBar();
  mountDock();
  mountLightbox();
};

if (document.readyState === 'loading') {
  document.addEventListener('DOMContentLoaded', boot, { once: true });
} else {
  boot();
}
