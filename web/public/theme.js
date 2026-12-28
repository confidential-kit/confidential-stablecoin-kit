// SPDX-License-Identifier: Apache-2.0
// Sets the resolved theme before the page paints (THEME_INIT_SCRIPT of the kit, as a file because
// the page's policy forbids inline scripts).
(function () {
  var choice = null;
  try {
    choice = localStorage.getItem('sik-theme');
  } catch (e) {
    /* storage blocked: follow the system */
  }
  var dark = choice === 'dark' || (choice !== 'light' && window.matchMedia('(prefers-color-scheme: dark)').matches);
  document.documentElement.setAttribute('data-theme', dark ? 'dark' : 'light');
})();
