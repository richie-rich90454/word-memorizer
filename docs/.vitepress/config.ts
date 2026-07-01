import {defineConfig} from 'vitepress';
export default defineConfig({
    title: 'word-memorizer',
    description: 'Local-first vocabulary memorization desktop app',
    lang: 'en-US',
    lastUpdated: true,
    cleanUrls: true,
    themeConfig: {
        nav: [
            {text: 'Home', link: '/'},
            {text: 'Architecture', link: '/architecture/overview'},
            {text: 'Backend', link: '/backend/srs-engine'},
            {text: 'Contributing', link: '/contributing'}
        ],
        sidebar: {
            '/architecture/': [
                {
                    text: 'Architecture',
                    items: [
                        {text: 'Overview', link: '/architecture/overview'},
                        {text: 'DI Container', link: '/architecture/di-container'},
                        {text: 'Plugin System', link: '/architecture/plugin-system'}
                    ]
                }
            ],
            '/backend/': [
                {
                    text: 'Backend',
                    items: [
                        {text: 'SM-2 SRS Engine', link: '/backend/srs-engine'}
                    ]
                }
            ],
            '/testing/': [
                {
                    text: 'Testing',
                    items: [
                        {text: 'Strategy', link: '/testing/strategy'}
                    ]
                }
            ]
        },
        socialLinks: [
            {icon: 'github', link: 'https://github.com/your-org/word-memorizer'}
        ],
        footer: {
            message: 'Released under the MIT License.',
            copyright: 'Copyright © 2026 word-memorizer contributors'
        }
    }
});
