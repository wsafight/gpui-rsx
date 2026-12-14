import { expect, test, type Page } from '@playwright/test';

async function fitsViewport(page: Page) {
  const overflow = await page.evaluate(() => document.documentElement.scrollWidth - innerWidth);
  expect(overflow).toBeLessThanOrEqual(1);
}

async function openMobileNavigation(page: Page) {
  const menu = page.locator('button[popovertarget="starlight__sidebar"]');
  if (await menu.isVisible()) {
    await menu.click();
    await expect(page.locator('#starlight__sidebar')).toBeVisible();
  }
}

for (const locale of ['', 'zh-cn/']) {
  test(`${locale || 'en/'} example and install tabs match the published guides`, async ({ page }) => {
    await page.goto(locale);
    const workbench = page.locator('.workbench');
    const tabs = workbench.getByRole('tab');
    await tabs.first().focus();
    await page.keyboard.press('ArrowRight');
    await expect(workbench.getByRole('tabpanel')).toContainText('FontWeight::BOLD');
    await page.keyboard.press('ArrowRight');
    await expect(tabs.last()).toHaveAttribute('aria-selected', 'true');
    const install = workbench.getByRole('tabpanel');
    const kit = await install.locator('pre').first().innerText();
    const version = await page.locator('.header .rsx-brand .version').innerText();
    expect(kit).toContain(`gpui-rsx = "${version}"`);
    await expect(install).toContainText(`cargo install cargo-rsx --version ${version}`);
    await fitsViewport(page);
    await install.locator('a[href$="/compatibility/"]').click();
    await expect(page.locator('main pre').first()).toContainText(kit, { useInnerText: true });

    await page.goto(locale);
    await page.locator('[data-playground-example]').click();
    await expect(page).toHaveURL(new RegExp(`/${locale}playground/#.+`));
    await expect(page.locator('#rsx-source')).toHaveValue(locale ? /最近打开的项目/ : /Recent projects/);
    await expect(page.locator('#rsx-status')).toHaveAttribute('data-state', 'ready');
    await expect(page.locator('#rsx-expansion')).toContainText('FontWeight::BOLD');
  });

  test(`${locale || 'en/'} native example, breadcrumbs and split guide bookmarks`, async ({ page }) => {
    await page.goto(locale);
    const inspector = page.locator('.inspector');
    await expect(inspector.locator('.pad')).toBeVisible();
    await inspector.getByRole('checkbox').uncheck();
    await expect(inspector.locator('.pad')).toBeHidden();
    await expect(inspector.locator('strong')).toBeVisible();
    await expect(page.locator('main')).not.toContainText(locale ? '文档目录' : 'All guides');
    const footer = page.locator('footer.project-footer');
    await expect(footer).toBeVisible();
    const bottomGap = await footer.evaluate(element =>
      document.documentElement.scrollHeight - window.scrollY - element.getBoundingClientRect().bottom);
    expect(Math.abs(bottomGap)).toBeLessThanOrEqual(1);
    await expect(footer.locator('.version')).toHaveText(await page.locator('header .version').innerText());
    await expect(footer.locator('a[href$="/LICENSE"]')).toContainText('MIT');
    const gallery = page.locator('.showcase');
    const tabs = gallery.getByRole('tab');
    await tabs.first().focus();
    const panel = gallery.getByRole('tabpanel');
    for (const file of ['incident_console/view.rs', 'project_dashboard.rs', 'task_list.rs', 'component.rs']) {
      if (file !== 'incident_console/view.rs') await page.keyboard.press('ArrowRight');
      await expect(panel.locator(`a[href$="/${file}"]`)).toBeVisible();
      await expect.poll(() => panel.getByRole('img').evaluate((image: HTMLImageElement) => image.naturalWidth)).toBeGreaterThan(0);
      await fitsViewport(page);
    }
    await page.keyboard.press('Home');
    await panel.locator('a[href$="/examples/incident-console/"]').click();
    await expect(page).toHaveURL(new RegExp(`/${locale}examples/incident-console/$`));
    await expect(page.locator('main')).toContainText('snapshot.visible_indices');
    await expect(page.locator('#starlight__sidebar details[open] [aria-current="page"]')).toHaveCount(1);
    await fitsViewport(page);
    await page.locator('.article-path a').last().click();
    await expect(page).toHaveURL(new RegExp(`/${locale}examples/demos/$`));
    const anchor = locale ? '显式状态更新' : 'explicit-state-updates';
    await page.goto(`${locale}usage/syntax/?ref=old#${anchor}`);
    await expect(page).toHaveURL(new RegExp(`/${locale}usage/events/\\?ref=old#`));
    await expect(page.locator(`h2[id="${anchor}"]`)).toBeInViewport();
    await fitsViewport(page);
  });

  test(`${locale || 'en/'} task comparison, FAQ and quick fix agree with the Playground`, async ({ page }) => {
    await page.goto(locale);
    const pair = page.locator('.comparison pre');
    await expect(pair.first()).toContainText('row.line_through()');
    await expect(pair.last()).toContainText('whenClass');
    const question = page.locator('.faq details').last();
    await question.locator('summary').click();
    await expect(question.locator('p')).toBeVisible();
    await expect(question).toContainText('16px');
    await fitsViewport(page);
    await question.locator('summary').click();
    await expect(question.locator('p')).toBeHidden();

    const demo = page.locator('.editor-example .diagnostic');
    const apply = demo.getByRole('button');
    const link = demo.getByRole('link');
    const original = await link.getAttribute('href');
    await apply.click();
    await expect(demo.locator('mark')).toHaveText('flex-col');
    await expect(demo.locator('.success:visible')).toHaveCount(2);
    await apply.press('Enter');
    await expect(demo.locator('mark')).toHaveText('flex-colum');
    await expect(link).toHaveAttribute('href', original!);
    await apply.click();
    await link.click();
    await expect(page.locator('#rsx-status')).toHaveAttribute('data-state', 'ready');
    await expect(page.locator('#rsx-expansion')).toContainText('flex_col');
    await page.goBack();
    await page.goto(original!);
    await expect(page.locator('#rsx-status')).toHaveAttribute('data-state', 'error');
    await expect(page.locator('#rsx-diagnostics')).toContainText('flex-colum');
  });

  for (const theme of ['light', 'dark']) {
    test.describe(`${locale || 'en/'} ${theme}`, () => {
      test.beforeEach(async ({ page }) => {
        await page.addInitScript(value => localStorage.setItem('starlight-theme', value), theme);
      });

      test('home, navigation and tables stay usable', async ({ page }, info) => {
        await page.goto(locale);
        await expect(page.locator('html')).toHaveAttribute('data-theme', theme);
        await expect(page.locator('h1')).toContainText('GPUI');
        await fitsViewport(page);
        await page.screenshot({ path: info.outputPath('home.png'), fullPage: true });

        await page.goto(`${locale}getting-started/`);
        await openMobileNavigation(page);
        const essentials = page.locator('#starlight__sidebar details').first();
        await expect(essentials.locator('a').first()).toHaveAttribute('href', `/gpui-rsx/${locale}getting-started/`);
        await expect(essentials.locator(`a[href="/gpui-rsx/${locale}"]`)).toHaveCount(0);
        const demoLink = page.locator('#starlight__sidebar a').filter({ hasText: locale ? '可运行示例' : 'Runnable Demos' });
        await expect(demoLink).toHaveCount(1);
        await demoLink.click();
        await expect(page).toHaveURL(new RegExp(`/${locale}examples/demos/$`));
        await fitsViewport(page);

        await page.goto(`${locale}reference/api/`);
        const tables = page.locator('.sl-markdown-content table');
        expect(await tables.count()).toBeGreaterThan(0);
        await fitsViewport(page);
        const scrollers = await tables.evaluateAll(elements => elements
          .filter(table => table.scrollWidth > table.clientWidth)
          .map(table => {
            table.scrollLeft = table.scrollWidth;
            return table.scrollLeft;
          }));
        if (page.viewportSize()!.width < 600) {
          expect(scrollers.length).toBeGreaterThan(0);
          expect(scrollers.every(offset => offset > 0)).toBe(true);
        }
      });

      test('Playground edits, keyboard diagnostics and sharing work', async ({ page }) => {
        await page.goto(`${locale}playground/`);
        const source = page.locator('#rsx-source');
        const status = page.locator('#rsx-status');
        await expect(status).toHaveAttribute('data-state', 'ready');
        const invalid = '<div>{"中文😀"}<span class="flex-colum" /></div>';
        await source.fill(invalid);
        await expect(status).toHaveAttribute('data-state', 'error');
        const diagnostic = page.locator('#rsx-diagnostics button').filter({ hasText: 'flex-colum' }).first();
        await diagnostic.focus();
        await page.keyboard.press('Enter');
        await expect(source).toBeFocused();
        expect(await source.evaluate((element: HTMLTextAreaElement) => element.value.slice(element.selectionStart, element.selectionEnd))).toBe('flex-colum');

        const valid = '<div class="p-4 bg-brand">{"分享中文😀"}</div>';
        await source.fill(valid);
        await page.locator('.theme-panel summary').click();
        await expect(page.locator('#rsx-theme')).toBeVisible();
        await page.locator('#rsx-theme').fill('[colors]\nbrand = "#0f766e"');
        await page.locator('#rsx-tailwind').check();
        await expect(status).toHaveAttribute('data-state', 'ready');
        await expect(page.locator('#rsx-expansion')).toContainText('16f32');
        await expect.poll(async () => page.frameLocator('#rsx-preview').locator('body').innerText()).toContain('分享中文😀');
        await page.locator('#rsx-share').click();
        await expect(page).toHaveURL(/#.+/);
        await page.reload();
        await expect(source).toHaveValue(valid);
        await expect(page.locator('#rsx-theme')).toHaveValue('[colors]\nbrand = "#0f766e"');
        await expect(page.locator('#rsx-tailwind')).toBeChecked();
        await expect(status).toHaveAttribute('data-state', 'ready');
        await fitsViewport(page);
      });
    });
  }

  test(`${locale || 'en/'} theme choice survives navigation`, async ({ page }) => {
    await page.goto(`${locale}getting-started/`);
    await openMobileNavigation(page);
    await page.locator('starlight-theme-select select:visible').selectOption('dark');
    await expect(page.locator('html')).toHaveAttribute('data-theme', 'dark');
    await page.goto(`${locale}usage/syntax/`);
    await expect(page.locator('html')).toHaveAttribute('data-theme', 'dark');
    await openMobileNavigation(page);
    await page.locator('starlight-theme-select select:visible').selectOption('light');
    await page.reload();
    await expect(page.locator('html')).toHaveAttribute('data-theme', 'light');
  });
}

test('home navigation switches languages and restores focus after zoom', async ({ page }) => {
  await page.goto('');
  await page.locator('.actions .start').click();
  await expect(page.locator('#rsx-back-to-top')).toBeHidden();
  await page.locator('.rsx-brand').click();
  const language = page.locator('starlight-lang-select select:visible');
  await language.selectOption('/gpui-rsx/zh-cn/');
  await expect(page.locator('html')).toHaveAttribute('lang', /^zh/i);
  await page.locator('.showcase a[href$="/examples/incident-console/"]').click();
  const zoom = page.getByRole('button', { name: '放大查看截图' });
  await zoom.focus();
  await page.keyboard.press('Enter');
  const preview = page.getByRole('dialog', { name: '图片放大预览' });
  await expect(preview).toBeVisible();
  await expect.poll(() => preview.locator('img').evaluate((image: HTMLImageElement) => image.naturalWidth)).toBeGreaterThan(0);
  await page.keyboard.press('Escape');
  await expect(preview).toBeHidden();
  await expect(zoom).toBeFocused();
});
