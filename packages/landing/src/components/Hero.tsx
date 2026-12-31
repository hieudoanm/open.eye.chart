import { PiArrowRight, PiDownloadSimple, PiEye } from 'react-icons/pi';
import { EyeChartVisual } from '@/components/EyeChartVisual';
import { GITHUB, MAC_ARM64 } from '@/lib/links';
import Reveal from './Reveal';

const STATS: Array<[string, string]> = [
  ['5′', 'arcmin precision'],
  ['0', 'accounts or cloud'],
  ['100%', 'local-first'],
];

export const Hero = () => (
  <Reveal mode="animate" duration={0.55} y={24}>
    <section className="overflow-hidden pt-16 pb-16 md:pt-24">
      <div className="mx-auto grid w-full max-w-6xl items-center gap-12 px-5 lg:grid-cols-[1.05fr_0.95fr]">
        <div>
          <div className="badge border-primary/40 bg-primary/10 text-primary mb-5 gap-2 px-4 py-3">
            <PiEye className="h-4 w-4" />
            Native Rust · macOS and Windows
          </div>
          <h1 className="m-0 max-w-2xl text-4xl leading-[1.05] font-bold tracking-tight text-balance md:text-6xl">
            The eye chart, calibrated for your screen.
          </h1>
          <p className="text-base-content/60 mt-6 max-w-xl text-xl leading-8">
            Open Eye Chart renders Snellen, ETDRS and logMAR optotypes at exact
            physical sizes — sized in millimetres from the visual-angle
            specifications, not pixels guessed at. Calibrate your display once,
            step back to your testing distance, and measure your vision
            honestly.
          </p>
          <div className="mt-8 flex flex-wrap gap-3">
            <a href={MAC_ARM64} className="btn btn-primary btn-lg">
              <PiDownloadSimple className="h-5 w-5" />
              Download for macOS
            </a>
            <a
              href={GITHUB}
              target="_blank"
              rel="noreferrer"
              className="btn btn-ghost btn-lg">
              View source
              <PiArrowRight className="h-4 w-4" />
            </a>
          </div>
          <dl className="mt-10 grid grid-cols-3 gap-5">
            {STATS.map(([value, label]) => (
              <div key={label}>
                <dt className="text-2xl font-bold tabular-nums">{value}</dt>
                <dd className="text-base-content/60 m-0 text-sm">{label}</dd>
              </div>
            ))}
          </dl>
        </div>
        <EyeChartVisual />
      </div>
    </section>
  </Reveal>
);
