import type { Metadata } from 'next';
import './globals.css';

const DESCRIPTION =
  'A native Rust desktop app that renders calibrated Snellen, ETDRS and logMAR eye charts — optotypes sized in millimetres from exact visual-angle math, for honest self-testing at home. Not a diagnostic device. Free, open source, no accounts, no telemetry.';

const JSON_LD = {
  '@context': 'https://schema.org',
  '@graph': [
    {
      '@type': 'WebSite',
      name: 'open.eye.chart',
      url: 'https://hieudoanm.github.io/open.eye.chart/',
      description: DESCRIPTION,
    },
    {
      '@type': 'SoftwareApplication',
      name: 'Open Eye Chart',
      applicationCategory: 'HealthApplication',
      operatingSystem: 'macOS, Windows',
      description: DESCRIPTION,
      url: 'https://hieudoanm.github.io/open.eye.chart/',
      offers: { '@type': 'Offer', price: '0', priceCurrency: 'USD' },
    },
  ],
};

export const metadata: Metadata = {
  metadataBase: new URL('https://hieudoanm.github.io/open.eye.chart/'),
  title: 'Open Eye Chart — the eye chart, calibrated for your screen',
  description: DESCRIPTION,
  keywords: [
    'eye-chart',
    'snellen',
    'etdrs',
    'logmar',
    'visual-acuity',
    'optotypes',
    'rust',
    'macos',
    'local-first',
    'hieudoanm',
  ],
  openGraph: {
    title: 'Open Eye Chart — the eye chart, calibrated for your screen',
    description: DESCRIPTION,
    url: 'https://hieudoanm.github.io/open.eye.chart/',
    images: ['/og.png'],
  },
  twitter: { card: 'summary_large_image', images: ['/og.png'] },
};

// Applies the stored/system theme before first paint so there is no flash.
const themeScript = `(() => {
  try {
    const stored = localStorage.getItem('theme');
    const dark = window.matchMedia('(prefers-color-scheme: dark)').matches;
    document.documentElement.dataset.theme = stored || (dark ? '@open.eye.chart/workspace-dark' : '@open.eye.chart/workspace-light');
  } catch {
    document.documentElement.dataset.theme = '@open.eye.chart/workspace-light';
  }
})();`;

export default function RootLayout({
  children,
}: {
  children: React.ReactNode;
}) {
  return (
    <html lang="en" data-theme="@open.eye.chart/workspace-light">
      <head>
        <script dangerouslySetInnerHTML={{ __html: themeScript }} />
      </head>
      <body className="bg-base-100 text-base-content min-h-screen antialiased">
        {children}
        <script
          type="application/ld+json"
          dangerouslySetInnerHTML={{ __html: JSON.stringify(JSON_LD) }}
        />
      </body>
    </html>
  );
}
