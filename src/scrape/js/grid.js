async (spec) => {
  const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
  const clean = (s) => (s || '').replace(/\s+/g, ' ').trim().slice(0, 160);
  const largest = (img) => {
    let best = img.currentSrc || img.src;
    let bestWidth = 0;
    for (const part of (img.srcset || '').split(',')) {
      const [url, size] = part.trim().split(/\s+/);
      const width = parseFloat(size) || 0;
      if (url && width > bestWidth) { best = url; bestWidth = width; }
    }
    return best;
  };
  const usable = (img) => {
    const src = img.currentSrc || img.src;
    return src && !src.startsWith('data:') && (img.naturalWidth || img.width) >= spec.min_width;
  };
  const found = new Map();
  const add = (el, img) => {
    const thumb = img.currentSrc || img.src;
    const link = (el.href && String(el.href)) || el.closest('a')?.href || spec.page_link || null;
    const key = spec.page_link ? thumb : (link || thumb);
    if (found.has(key)) return;
    found.set(key, {
      page_url: link,
      thumb_url: thumb,
      image_url: largest(img),
      title: clean(img.alt || el.getAttribute('aria-label') || el.title || el.textContent || document.title),
    });
  };
  const collect = () => {
    for (const el of document.querySelectorAll(spec.anchor)) {
      let node = el;
      let img = null;
      for (let depth = 0; depth <= spec.depth && node && !img; depth++) {
        img = node.matches(spec.image) ? node : node.querySelector(spec.image);
        if (img && !usable(img)) img = null;
        if (!img) node = node.parentElement;
      }
      if (img) add(el, img);
    }
  };
  let idle = 0;
  for (let round = 0; round < spec.rounds && found.size < spec.limit && idle < 3; round++) {
    const before = found.size;
    collect();
    idle = found.size === before ? idle + 1 : 0;
    window.scrollBy(0, Math.round(window.innerHeight * 1.6));
    await sleep(spec.pause_ms);
  }
  collect();
  if (found.size === 0 && spec.fallback) {
    for (const img of document.querySelectorAll('img')) {
      if (usable(img) && (img.naturalWidth || 0) >= 200) add(img, img);
    }
  }
  return JSON.stringify([...found.values()].slice(0, spec.limit));
}
