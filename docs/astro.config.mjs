import { defineConfig } from 'astro/config';
import starlight from '@astrojs/starlight';

function group(label, zh, items, collapsed = true) {
  return { label, translations: { 'zh-CN': zh }, items, collapsed };
}

export default defineConfig({
  site: 'https://wsafight.github.io',
  base: '/gpui-rsx',
  integrations: [
    starlight({
      title: 'GPUI-RSX',
      description: 'A compile-time RSX macro for GPUI.',
      favicon: '/favicon.svg',
      customCss: ['./src/styles/custom.css'],
      components: {
        SiteTitle: './src/components/SiteTitle.astro',
        Footer: './src/components/SiteFooter.astro',
        PageTitle: './src/components/ArticleTitle.astro',
        Hero: './src/components/HomeHero.astro',
        Head: './src/components/SiteHead.astro',
        LanguageSelect: './src/components/LanguageSelect.astro',
      },
      expressiveCode: {
        themes: ['github-dark', 'github-light'],
        styleOverrides: {
          borderRadius: '0.5rem',
          codeFontSize: '0.875rem',
          codeLineHeight: '1.65',
          codePaddingBlock: '1rem',
        },
      },
      defaultLocale: 'root',
      locales: {
        root: {
          label: 'English',
          lang: 'en',
        },
        'zh-cn': {
          label: '简体中文',
          lang: 'zh-CN',
        },
      },
      editLink: {
        baseUrl: 'https://github.com/wsafight/gpui-rsx/edit/main/docs/',
      },
      social: [
        {
          icon: 'github',
          label: 'GitHub',
          href: 'https://github.com/wsafight/gpui-rsx',
        },
      ],
      sidebar: [
        group('Essentials', '入门', [
          { slug: '', label: 'Overview', translations: { 'zh-CN': '文档首页' } },
          'getting-started', 'examples/counter', 'compatibility', 'playground',
        ], false),
        group('RSX syntax', 'RSX 语法', [
          'usage/syntax', 'usage/attributes', 'usage/children', 'usage/control-flow', 'usage/events', 'usage/ids',
        ], false),
        group('Components', '组件', [
          'usage/components', 'usage/define-components', 'usage/slots', 'usage/props', 'guides/gpui-component',
        ]),
        group('Styling', '样式与主题', [
          'usage/class', 'usage/state-classes', 'usage/utilities', 'guides/theming',
        ]),
        group('Examples', '原生示例', ['examples/demos', 'examples/incident-console'], false),
        group('Development tools', '开发工具', [
          'guides/tooling', 'tooling/checks', 'tooling/convert', 'tooling/editors',
        ]),
        group('View patterns', '视图实践', ['guides/best-practices', 'guides/lists', 'guides/view-state']),
        group('Performance', '性能与测量', [
          'guides/performance', 'performance/classes', 'performance/render', 'performance/builds',
          'performance/reload', 'performance/native', 'performance/benchmarks',
        ]),
        group('Migration', '升级与迁移', [
          'guides/migration', 'migration/kit', 'migration/spacing', 'migration/incremental',
          'migration/builder', 'migration/history', 'migration/legacy',
        ]),
        group('Troubleshooting', '排错', [
          'guides/troubleshooting', 'troubleshooting/parser', 'troubleshooting/classes',
          'troubleshooting/conditions', 'troubleshooting/identity', 'troubleshooting/types',
          'troubleshooting/runtime', 'troubleshooting/hot-reload', 'troubleshooting/dependencies',
        ]),
        group('Reference', '参考', ['reference/api', 'reference/release-checklist']),
      ],
    }),
  ],
});
