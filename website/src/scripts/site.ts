const REPO = "vctrchappot/Thermion";
const RELEASE_API = `https://api.github.com/repos/${REPO}/releases/latest`;
const reducedMotion = window.matchMedia("(prefers-reduced-motion: reduce)").matches;

document.documentElement.classList.add("js-ready");

// 1. Sticky nav compaction + persistent Download CTA after hero exits
const header = document.querySelector<HTMLElement>("[data-site-header]");
const heroSentinel = document.querySelector<HTMLElement>("[data-hero-sentinel]");

if (header) {
  const onScroll = () => {
    header.classList.toggle("is-compact", window.scrollY > 18);
  };
  onScroll();
  window.addEventListener("scroll", onScroll, { passive: true });

  if (heroSentinel && header.dataset.alwaysCta !== "true") {
    const observer = new IntersectionObserver(
      (entries) => {
        const entry = entries[0];
        header.classList.toggle("show-cta", !entry.isIntersecting);
      },
      { rootMargin: "-72px 0px 0px 0px", threshold: 0 },
    );
    observer.observe(heroSentinel);
  }
}

// 2. Scroll-linked Hero 3D tilt (discrete data-tilt="9" -> "0", CSP-safe, zero inline styles)
const preview = document.querySelector<HTMLElement>("[data-app-preview]");
if (preview) {
  if (reducedMotion) {
    preview.dataset.tilt = "0";
  } else {
    let raf = 0;
    const updateTilt = () => {
      raf = 0;
      const rect = preview.getBoundingClientRect();
      const vh = window.innerHeight || 900;
      // Flatten smoothly as the top of the preview travels from 78% viewport height up to 22%
      const progress = Math.min(1, Math.max(0, (vh * 0.78 - rect.top) / (vh * 0.56)));
      const deg = Math.round((1 - progress) * 9);
      preview.dataset.tilt = String(deg);
    };
    const schedule = () => {
      if (!raf) raf = window.requestAnimationFrame(updateTilt);
    };
    updateTilt();
    window.addEventListener("scroll", schedule, { passive: true });
    window.addEventListener("resize", schedule, { passive: true });
  }
}

// 3. Mobile navigation drawer
const navToggle = document.querySelector<HTMLButtonElement>("[data-nav-toggle]");
const siteNav = document.querySelector<HTMLElement>("[data-site-nav]");
if (navToggle && siteNav) {
  const closeNav = () => {
    siteNav.classList.remove("is-open");
    navToggle.setAttribute("aria-expanded", "false");
  };
  navToggle.addEventListener("click", () => {
    const open = siteNav.classList.toggle("is-open");
    navToggle.setAttribute("aria-expanded", String(open));
  });
  window.addEventListener("keydown", (e) => {
    if (e.key === "Escape") closeNav();
  });
}

// 4. Gentle reveal-on-scroll (once only) + Big-number count-up once on reveal
const revealEls = document.querySelectorAll<HTMLElement>("[data-reveal]");
const animateCounter = (root: Element) => {
  const counter = root.querySelector<HTMLElement>("[data-count-to]");
  if (!counter || counter.dataset.counted === "true") return;
  counter.dataset.counted = "true";
  const target = Number(counter.dataset.countTo ?? "0");
  const prefix = counter.dataset.countPrefix ?? "";
  const suffix = counter.dataset.countSuffix ?? "";
  if (reducedMotion || target === 0) {
    counter.textContent = `${prefix}${target}${suffix}`;
    return;
  }
  const start = performance.now();
  const duration = 680;
  const step = (now: number) => {
    const t = Math.min(1, (now - start) / duration);
    const eased = 1 - Math.pow(1 - t, 3);
    const val = Math.round(eased * target);
    counter.textContent = `${prefix}${val}${suffix}`;
    if (t < 1) window.requestAnimationFrame(step);
  };
  window.requestAnimationFrame(step);
};

if (revealEls.length) {
  if (reducedMotion || !("IntersectionObserver" in window)) {
    revealEls.forEach((el) => el.classList.add("is-visible"));
  } else {
    const revealObs = new IntersectionObserver(
      (entries, obs) => {
        entries.forEach((entry) => {
          if (entry.isIntersecting) {
            entry.target.classList.add("is-visible");
            animateCounter(entry.target);
            obs.unobserve(entry.target);
          }
        });
      },
      { threshold: 0.12, rootMargin: "0px 0px -36px 0px" },
    );
    revealEls.forEach((el) => revealObs.observe(el));
  }
}

// 5. Interactive Theme Switcher (click + keyboard arrows)
const themeBtns = Array.from(document.querySelectorAll<HTMLButtonElement>("[data-preview-theme-btn]"));
if (preview && themeBtns.length) {
  const activate = (btn: HTMLButtonElement, focus = false) => {
    const theme = btn.dataset.previewThemeBtn || "matte";
    preview.dataset.previewTheme = theme;
    themeBtns.forEach((b) => b.setAttribute("aria-pressed", String(b === btn)));
    if (focus) btn.focus();
  };

  themeBtns.forEach((btn, idx) => {
    btn.addEventListener("click", () => activate(btn));
    btn.addEventListener("keydown", (e) => {
      if (e.key === "ArrowRight") {
        e.preventDefault();
        activate(themeBtns[(idx + 1) % themeBtns.length], true);
      } else if (e.key === "ArrowLeft") {
        e.preventDefault();
        activate(themeBtns[(idx - 1 + themeBtns.length) % themeBtns.length], true);
      }
    });
  });
}

// 5b. Mobile Hero preview expand/collapse toggle
const mobileExpandBtn = document.querySelector<HTMLButtonElement>("[data-mobile-expand]");
if (preview && mobileExpandBtn) {
  mobileExpandBtn.addEventListener("click", () => {
    const expanded = preview.dataset.mobileExpanded === "true";
    const next = !expanded;
    preview.dataset.mobileExpanded = String(next);
    mobileExpandBtn.setAttribute("aria-expanded", String(next));
    mobileExpandBtn.textContent = next ? "Show CPU & GPU only" : "View full dashboard";
  });
}

// 6. Gentle live-ticking simulated metrics (respects reduced motion)
const simNodes = document.querySelectorAll<HTMLElement>("[data-sim-metric]");
if (simNodes.length && !reducedMotion) {
  const frames = [
    { cpuTemp: "52", cpuLoad: "24", cpuClock: "4.65", cpuPower: "51", gpuTemp: "69", gpuHotspot: "79", gpuLoad: "74", gpuFan: "1680", gpuPower: "194", ramUsed: "14.8", ramPct: "46", diskRead: "14.2 MB/s", diskWrite: "4.8 MB/s", netDown: "12.4 MB/s", netUp: "1.6 MB/s" },
    { cpuTemp: "53", cpuLoad: "27", cpuClock: "4.72", cpuPower: "54", gpuTemp: "70", gpuHotspot: "80", gpuLoad: "77", gpuFan: "1710", gpuPower: "201", ramUsed: "14.9", ramPct: "47", diskRead: "18.6 MB/s", diskWrite: "5.2 MB/s", netDown: "14.1 MB/s", netUp: "1.9 MB/s" },
    { cpuTemp: "51", cpuLoad: "21", cpuClock: "4.58", cpuPower: "49", gpuTemp: "68", gpuHotspot: "78", gpuLoad: "71", gpuFan: "1645", gpuPower: "188", ramUsed: "14.8", ramPct: "46", diskRead: "9.4 MB/s", diskWrite: "3.9 MB/s", netDown: "10.8 MB/s", netUp: "1.4 MB/s" },
    { cpuTemp: "52", cpuLoad: "25", cpuClock: "4.68", cpuPower: "52", gpuTemp: "69", gpuHotspot: "79", gpuLoad: "75", gpuFan: "1690", gpuPower: "197", ramUsed: "15.0", ramPct: "47", diskRead: "15.8 MB/s", diskWrite: "6.1 MB/s", netDown: "13.2 MB/s", netUp: "1.8 MB/s" },
  ] as const;

  let tick = 0;
  window.setInterval(() => {
    if (document.hidden) return;
    tick = (tick + 1) % frames.length;
    const sample = frames[tick];
    simNodes.forEach((node) => {
      const key = node.dataset.simMetric as keyof typeof sample;
      if (key in sample) node.textContent = sample[key];
    });
  }, 2400);
}

// 7. Sticky Accordion Scrollytelling Capabilities (scroll-linked track + click + 01 / 05 counter)
const walkthroughTrack = document.querySelector<HTMLElement>("[data-walkthrough-track]");
const walkthrough = document.querySelector<HTMLElement>("[data-walkthrough]");
if (walkthrough) {
  const steps = Array.from(walkthrough.querySelectorAll<HTMLElement>("[data-walk-step]"));
  const triggers = Array.from(walkthrough.querySelectorAll<HTMLButtonElement>("[data-walk-trigger]"));
  const views = Array.from(walkthrough.querySelectorAll<HTMLElement>("[data-walk-view]"));
  const counterEl = walkthrough.querySelector<HTMLElement>("[data-walk-counter]");
  const totalSteps = steps.length;
  let currentIdx = 0;

  const setStepByIndex = (idx: number) => {
    const clamped = Math.max(0, Math.min(totalSteps - 1, idx));
    currentIdx = clamped;
    const activeId = steps[clamped]?.dataset.walkStep;
    if (!activeId) return;

    steps.forEach((s, i) => {
      s.classList.toggle("is-active", i === clamped);
    });
    triggers.forEach((t, i) => {
      t.setAttribute("aria-expanded", String(i === clamped));
    });
    views.forEach((v) => {
      v.classList.toggle("is-active", v.dataset.walkView === activeId);
    });
    if (counterEl) {
      const cur = String(clamped + 1).padStart(2, "0");
      const tot = String(totalSteps).padStart(2, "0");
      counterEl.textContent = `${cur} / ${tot}`;
    }
  };

  triggers.forEach((trigger, i) => {
    trigger.addEventListener("click", () => {
      setStepByIndex(i);
      // On desktop sticky track, scroll to the matching segment so scroll-spy stays synced
      if (walkthroughTrack && window.innerWidth > 960 && !reducedMotion) {
        const trackRect = walkthroughTrack.getBoundingClientRect();
        const trackTop = trackRect.top + window.scrollY;
        const pinTopOffset = window.innerHeight * 0.12;
        const pinHeight = walkthrough.offsetHeight || window.innerHeight * 0.7;
        const scrollable = Math.max(1, walkthroughTrack.offsetHeight - pinHeight);
        const targetProgress = totalSteps > 1 ? (i + 0.18) / totalSteps : 0;
        const targetY = trackTop - pinTopOffset + Math.min(scrollable, Math.max(0, targetProgress * scrollable));
        window.scrollTo({ top: Math.round(targetY), behavior: "smooth" });
      }
    });
  });

  if (walkthroughTrack && !reducedMotion) {
    let walkRaf = 0;
    const syncScrollStep = () => {
      walkRaf = 0;
      if (window.innerWidth <= 960) return;
      const trackRect = walkthroughTrack.getBoundingClientRect();
      const pinHeight = walkthrough.offsetHeight || window.innerHeight * 0.7;
      const scrollable = Math.max(1, walkthroughTrack.offsetHeight - pinHeight);
      const pinTopOffset = window.innerHeight * 0.12;
      const traveled = pinTopOffset - trackRect.top;
      const progress = Math.min(0.9999, Math.max(0, traveled / scrollable));
      const idx = Math.floor(progress * totalSteps);
      if (idx !== currentIdx) setStepByIndex(idx);
    };
    const scheduleWalk = () => {
      if (!walkRaf) walkRaf = window.requestAnimationFrame(syncScrollStep);
    };
    syncScrollStep();
    window.addEventListener("scroll", scheduleWalk, { passive: true });
    window.addEventListener("resize", scheduleWalk, { passive: true });
  }
}

// 8. Copy buttons with accessible aria-live confirmation
const liveRegion = document.querySelector<HTMLElement>("[data-live-region]");
document.querySelectorAll<HTMLButtonElement>("[data-copy]").forEach((btn) => {
  btn.addEventListener("click", async () => {
    const text = btn.dataset.copy ?? "";
    const label = btn.dataset.copyLabel ?? "Text";
    const textEl = btn.querySelector<HTMLElement>("[data-copy-text]");
    try {
      await navigator.clipboard.writeText(text);
      btn.classList.add("is-copied");
      if (textEl) textEl.textContent = "Copied";
      if (liveRegion) liveRegion.textContent = `Copied ${label} to clipboard.`;
      window.setTimeout(() => {
        btn.classList.remove("is-copied");
        if (textEl) textEl.textContent = "Copy";
      }, 1800);
    } catch {
      if (liveRegion) liveRegion.textContent = `Clipboard unavailable. Select ${label} manually.`;
    }
  });
});

// 9. Accessible ARIA Tabs (Download -> Build from source)
document.querySelectorAll<HTMLElement>("[data-tabs]").forEach((group) => {
  const tabs = Array.from(group.querySelectorAll<HTMLButtonElement>('[role="tab"]'));
  const panels = Array.from(group.querySelectorAll<HTMLElement>('[role="tabpanel"]'));

  const selectTab = (index: number, focus = false) => {
    tabs.forEach((tab, i) => {
      const active = i === index;
      tab.setAttribute("aria-selected", String(active));
      tab.tabIndex = active ? 0 : -1;
      if (active && focus) tab.focus();
    });
    panels.forEach((panel, i) => {
      panel.hidden = i !== index;
    });
  };

  tabs.forEach((tab, i) => {
    tab.addEventListener("click", () => selectTab(i));
    tab.addEventListener("keydown", (e) => {
      if (e.key === "ArrowRight") {
        e.preventDefault();
        selectTab((i + 1) % tabs.length, true);
      } else if (e.key === "ArrowLeft") {
        e.preventDefault();
        selectTab((i - 1 + tabs.length) % tabs.length, true);
      } else if (e.key === "Home") {
        e.preventDefault();
        selectTab(0, true);
      } else if (e.key === "End") {
        e.preventDefault();
        selectTab(tabs.length - 1, true);
      }
    });
  });
});

// 10. Policy Table of Contents Scroll-Spy
const tocNav = document.querySelector<HTMLElement>("[data-toc]");
if (tocNav && "IntersectionObserver" in window) {
  const tocLinks = Array.from(tocNav.querySelectorAll<HTMLAnchorElement>("[data-toc-link]"));
  const sections = tocLinks
    .map((link) => {
      const id = link.dataset.tocLink;
      return id ? document.getElementById(id) : null;
    })
    .filter((el): el is HTMLElement => el !== null);

  if (sections.length) {
    const spy = new IntersectionObserver(
      (entries) => {
        const visible = entries.find((e) => e.isIntersecting);
        if (!visible) return;
        const activeId = visible.target.id;
        tocLinks.forEach((link) => {
          link.classList.toggle("is-active", link.dataset.tocLink === activeId);
        });
      },
      { rootMargin: "-15% 0px -72% 0px", threshold: 0 },
    );
    sections.forEach((sec) => spy.observe(sec));
  }
}

// 11. Download page Windows OS hint
const osBanner = document.querySelector<HTMLElement>("[data-os-banner]");
if (osBanner && /Windows/i.test(navigator.userAgent || "")) {
  osBanner.textContent = "Windows detected — Thermion-Setup.exe (x64) is highlighted below.";
  osBanner.classList.add("is-visible");
}

// 12. Progressive GitHub release version & size refresh
const versionEls = document.querySelectorAll<HTMLElement>("[data-release-version]");
const dateEls = document.querySelectorAll<HTMLElement>("[data-release-date]");
const setupSizeEls = document.querySelectorAll<HTMLElement>("[data-setup-size]");
const portableSizeEls = document.querySelectorAll<HTMLElement>("[data-portable-size]");

if (versionEls.length || setupSizeEls.length || portableSizeEls.length) {
  const formatMb = (bytes: number) => `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
  fetch(RELEASE_API, { headers: { Accept: "application/vnd.github+json" } })
    .then((res) => (res.ok ? res.json() : null))
    .then((release) => {
      if (!release || !release.tag_name) return;
      versionEls.forEach((el) => { el.textContent = release.tag_name; });
      if (typeof release.published_at === "string") {
        const date = release.published_at.slice(0, 10);
        dateEls.forEach((el) => { el.textContent = date; });
      }
      if (Array.isArray(release.assets)) {
        const setup = release.assets.find((a: { name?: string }) => a.name === "Thermion-Setup.exe");
        const portable = release.assets.find((a: { name?: string }) => a.name === "Thermion-Portable.exe");
        if (setup && typeof setup.size === "number") {
          setupSizeEls.forEach((el) => { el.textContent = formatMb(setup.size); });
        }
        if (portable && typeof portable.size === "number") {
          portableSizeEls.forEach((el) => { el.textContent = formatMb(portable.size); });
        }
      }
    })
    .catch(() => {
      // Static verified fallbacks remain visible.
    });
}
