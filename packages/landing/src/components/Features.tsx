import {
  PiBezierCurve,
  PiEye,
  PiGridFour,
  PiPaintBrush,
  PiRuler,
  PiShieldCheck,
} from 'react-icons/pi';
import type { IconType } from 'react-icons';
import Reveal from './Reveal';

interface Feature {
  icon: IconType;
  title: string;
  body: string;
}

const FEATURES: Feature[] = [
  {
    icon: PiBezierCurve,
    title: 'Sized in millimetres, not pixels',
    body: 'Optotypes are computed from the visual-angle specifications with exact tangent math — a 6/6 letter is 8.73 mm tall at six metres, on your screen, every time. The sizing core is pure Rust with unit tests against optometric reference values.',
  },
  {
    icon: PiRuler,
    title: 'Calibrated to your display',
    body: 'A one-minute calibration — hold a bank card or ruler to the screen — pins down true physical density, so the millimetres the math demands are the millimetres you get. No measuring tape gymnastics afterward.',
  },
  {
    icon: PiGridFour,
    title: 'Snellen, ETDRS and logMAR',
    body: 'The classic Snellen series, the research-grade ETDRS layout, and logMAR scoring for anyone who wants a number rather than a fraction. Letters come from the standard legibility-balanced optotype sets.',
  },
  {
    icon: PiEye,
    title: 'Any testing distance',
    body: 'Six metres rarely fits a living room. Pick the distance you actually have — two, three, four metres — and every letter rescales so it subtends exactly the angle the specification intends.',
  },
  {
    icon: PiShieldCheck,
    title: 'Honest about what it is',
    body: 'A self-testing and monitoring tool, not a diagnostic device. The app says so plainly, the copy never claims medical measurement, and your results never leave the machine.',
  },
  {
    icon: PiPaintBrush,
    title: 'Native and verifiable',
    body: 'Rust plus the Rune framework — crisp vector letters at any size, fully offline, with deterministic headless rendering so visual regressions are diffable snapshots rather than eyeballs.',
  },
];

export const Features = () => (
  <Reveal duration={0.5}>
    <section id="features" className="bg-base-200 py-16">
      <div className="mx-auto max-w-6xl px-5">
        <div className="mx-auto mb-10 max-w-2xl text-center">
          <h2 className="m-0 text-3xl font-bold tracking-tight text-balance md:text-4xl">
            A measurement, not a guess
          </h2>
          <p className="text-base-content/60 mt-4 text-lg">
            Exact optometric math, honest scope, and a native Rust window that
            renders letters instead of approximating them.
          </p>
        </div>
        <div className="grid gap-4 md:grid-cols-2 lg:grid-cols-3">
          {FEATURES.map((feature) => (
            <article
              key={feature.title}
              className="card border-base-300 bg-base-100 border">
              <div className="card-body p-6">
                <feature.icon className="text-primary h-6 w-6" />
                <h3 className="m-0 mt-2 font-semibold">{feature.title}</h3>
                <p className="text-base-content/60 m-0 text-sm leading-6">
                  {feature.body}
                </p>
              </div>
            </article>
          ))}
        </div>
      </div>
    </section>
  </Reveal>
);
