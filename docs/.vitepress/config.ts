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
            {text: 'Frontend', link: '/frontend/component-tree'},
            {text: 'Contributing', link: '/contributing'},
            {text: 'FAQ', link: '/faq'}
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
                        {text: 'SM-2 SRS Engine', link: '/backend/srs-engine'},
                        {text: 'Study Modes', link: '/backend/study-modes'},
                        {text: 'Dictionary', link: '/backend/dictionary'},
                        {text: 'TTS', link: '/backend/tts'},
                        {text: 'Sentence Mining', link: '/backend/sentence-mining'},
                        {text: 'Gamification', link: '/backend/gamification'},
                        {text: 'Import / Export', link: '/backend/import-export'},
                        {text: 'i18n', link: '/backend/i18n'}
                    ]
                }
            ],
            '/frontend/': [
                {
                    text: 'Frontend',
                    items: [
                        {text: 'Component Tree', link: '/frontend/component-tree'},
                        {text: 'Accessibility', link: '/frontend/accessibility'},
                        {text: 'Animations', link: '/frontend/animations'}
                    ]
                }
            ],
            '/testing/': [
                {
                    text: 'Testing',
                    items: [
                        {text: 'Strategy', link: '/testing/strategy'},
                        {text: 'Coverage', link: '/testing/coverage'}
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
