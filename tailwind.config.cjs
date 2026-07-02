/** @type {import('tailwindcss').Config} */
module.exports={
    content: ['./index.html', './app/src/**/*.{ts,tsx}'],
    darkMode: ['class', '[data-theme="dark"]'],
    theme: {
        extend: {
            colors: {
                primary: {
                    DEFAULT: 'var(--color-primary)',
                    light: 'var(--color-primary-light)',
                    dark: 'var(--color-primary-dark)'
                },
                accent: 'var(--color-accent)',
                surface: 'var(--color-surface)',
                bg: 'var(--color-bg)',
                'text-muted': 'var(--color-text-muted)',
                error: 'var(--color-error)',
                warning: 'var(--color-warning)',
                success: 'var(--color-success)'
            },
            fontFamily: {
                sans: ['Noto Sans', 'sans-serif']
            }
        }
    },
    plugins: []
};
