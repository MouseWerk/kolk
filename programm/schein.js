// Setzt den Lichtschein der App in Chat und Kolk Code fort. Derselbe Verlauf steht in ui/kolk.html.
// Er liegt als reines Licht über der Seite, nimmt keine Klicks an und ist auf das ganze Fenster berechnet, daher ohne Kante zur Seitenleiste.
(() => {
  if (window.top !== window) return;
  const e = document.createElement('div'); e.setAttribute('aria-hidden', 'true');
  const lege = (x, s) => { e.style.cssText = `position:fixed;left:${-x}px;top:-44px;width:calc(100vw + ${x}px);height:calc(100vh + 44px);z-index:2147483646;pointer-events:none;opacity:${s};mix-blend-mode:screen;background:radial-gradient(58% 74% at 8% -6%,rgba(26,112,190,.58),rgba(22,98,168,.3) 42%,rgba(16,80,140,.09) 74%,transparent),radial-gradient(48% 66% at 104% 30%,rgba(24,120,190,.42),rgba(20,100,160,.2) 45%,rgba(16,80,130,.06) 76%,transparent),radial-gradient(78% 58% at 54% 112%,rgba(46,138,208,.5),rgba(32,112,176,.25) 42%,rgba(20,86,140,.07) 76%,transparent)`; };
  window.kolkSchein = (x, s) => { try { sessionStorage.kolk = JSON.stringify([x, s]); } catch {} lege(x, s); };
  let w = [window.kolkX ?? 276, window.kolkS ?? 1]; try { w = JSON.parse(sessionStorage.kolk) ?? w; } catch {} lege(...w);
  const rein = () => { if (!e.isConnected) document.body.append(e); };
  addEventListener('DOMContentLoaded', () => { rein(); new MutationObserver(rein).observe(document.body, { childList: true }); });
})();
