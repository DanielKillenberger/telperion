// Use the unmodified live harness, including its deadlines, on a browser
// reporting four logical cores (the production pool then starts 3 workers).
import { chromium } from 'playwright';
const launch = chromium.launch.bind(chromium);
chromium.launch = async options => {
  const browser = await launch(options);
  const newPage = browser.newPage.bind(browser);
  browser.newPage = async pageOptions => {
    const page = await newPage(pageOptions);
    const session = await page.context().newCDPSession(page);
    await session.send('Emulation.setHardwareConcurrencyOverride', {hardwareConcurrency: 4});
    console.log('Logical cores reported to the page', await page.evaluate(() => navigator.hardwareConcurrency));
    return page;
  };
  return browser;
};
await import('../../../scripts/test-landscape.mjs');
