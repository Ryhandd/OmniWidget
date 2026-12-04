import { render } from 'preact';
import './themes/tailwind.css';
import './themes/base.css';
import { App } from './shell/App';
import { loadSavedTheme } from './themes/theme';
import { loadAppearance } from './themes/appearance';
import { startDock } from './core/dock';
import { startActivityReporter } from './core/activity';
import { startIndicatorBridge } from './core/indicators';
import { startPomodoroBridge } from './core/pomodoro';

startDock(); // data-edge/data-layout dari cache dulu: tanpa kedip saat startup
startActivityReporter();
startIndicatorBridge();
startPomodoroBridge(); // hitung mundur Pomodoro di pill (timer aslinya di Rust)

loadSavedTheme().finally(() => {
  loadAppearance();
  render(<App />, document.getElementById('app')!);
});
