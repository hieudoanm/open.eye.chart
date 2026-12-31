// A static Snellen chart snapshot: descending rows of optotypes with acuity
// labels, echoing what the app renders — calibrated letter sizes, honest
// physical measurement, quiet monochrome with a single accent line.
const LINES: Array<{ letters: string; acuity: string; size: string }> = [
  { letters: 'E', acuity: '6/60', size: 'text-6xl' },
  { letters: 'F P', acuity: '6/36', size: 'text-5xl' },
  { letters: 'T O Z', acuity: '6/24', size: 'text-4xl' },
  { letters: 'L P E D', acuity: '6/18', size: 'text-3xl' },
  { letters: 'P E C F D', acuity: '6/12', size: 'text-2xl' },
  { letters: 'E D F C Z P', acuity: '6/9', size: 'text-xl' },
  { letters: 'F E L O P Z D', acuity: '6/6', size: 'text-base' },
];

export const EyeChartVisual = () => (
  <div className="relative mx-auto w-full max-w-lg">
    <div className="card border-base-300 bg-base-100 rotate-1 border">
      <div className="card-body px-8 py-8">
        <div className="space-y-3">
          {LINES.map((line) => (
            <div key={line.acuity} className="flex items-baseline gap-4">
              <div
                className={`text-base-content flex-1 text-center font-mono font-bold tracking-[0.35em] whitespace-nowrap ${line.size}`}>
                {line.letters}
              </div>
              <div className="text-base-content/40 w-10 font-mono text-xs tabular-nums">
                {line.acuity}
              </div>
            </div>
          ))}
        </div>
        <div className="border-primary/60 mt-6 flex items-center justify-between border-t-2 pt-3">
          <span className="text-primary font-mono text-xs font-semibold tracking-widest">
            8.73 mm
          </span>
          <span className="text-base-content/40 font-mono text-xs">
            measured, not approximated
          </span>
        </div>
      </div>
    </div>
    <div className="badge border-primary/40 bg-primary/10 text-primary absolute -top-3 -right-2 rotate-3 px-3 py-3 font-mono text-xs">
      5 arcmin · exact
    </div>
  </div>
);
