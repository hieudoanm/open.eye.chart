import { PiArrowRight, PiCheck } from 'react-icons/pi';
import { GITHUB } from '@/lib/links';
import Reveal from './Reveal';

const STEPS = [
  'You calibrate once: hold a bank card or ruler against the screen, and the app pins down the display’s true physical density.',
  'You pick a testing distance that fits your room — the math rescales every optotype so it subtends exactly its specified visual angle from where you stand.',
  'The pure eye-core crate computes letter heights in millimetres with exact tangent math — the same equations, unit-tested against optometric reference values.',
  'The Rune shell converts millimetres to screen points through the measured density and renders crisp vector optotypes — no pixel hardcoding anywhere.',
  'Headless capture renders the same frames off-screen, so visual regressions are diffable snapshots rather than eyeballs.',
];

const BUILD_COMMANDS = [
  'git clone https://github.com/hieudoanm/open.eye.chart.git',
  'cd open.eye.chart',
  'cargo test --workspace',
  'cargo run -p @open.eye.chart/workspace',
];

export const HowItWorks = () => (
  <Reveal duration={0.5}>
    <section id="how-it-works" className="py-16">
      <div className="mx-auto grid max-w-6xl gap-10 px-5 lg:grid-cols-2 lg:items-center">
        <div>
          <div className="badge border-primary/40 bg-primary/10 text-primary mb-4">
            How it works
          </div>
          <h2 className="m-0 text-3xl font-bold tracking-tight md:text-4xl">
            Arcminutes in, millimetres out.
          </h2>
          <ul className="text-base-content/70 mt-6 space-y-3 text-sm">
            {STEPS.map((step) => (
              <li key={step.slice(0, 32)} className="flex gap-3">
                <PiCheck className="text-primary mt-0.5 h-5 w-5 shrink-0" />
                {step}
              </li>
            ))}
          </ul>
          <a
            href={`${GITHUB}/tree/master/docs`}
            target="_blank"
            rel="noreferrer"
            className="btn btn-neutral mt-7">
            Read the design docs
            <PiArrowRight className="h-4 w-4" />
          </a>
        </div>
        <div className="mockup-code bg-base-200 text-base-content/80 border-base-300 border text-sm">
          {BUILD_COMMANDS.map((command) => (
            <pre key={command} data-prefix="$">
              <code>{command}</code>
            </pre>
          ))}
        </div>
      </div>
    </section>
  </Reveal>
);
