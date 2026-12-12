# /tsconfig.json

```json
{
  "compilerOptions": {
    "strict": true
  },
  "files": ["panel.ts"]
}
```

# /panel.ts

```ts
import {Directive, EventEmitter, Input, Output} from '@angular/core';

// Constants declared in the same file resolve in local compilation mode too.
const NAMES = {hint: 'hintAlias', closed: 'closedAlias'} as const;
const LABEL_ALIAS = 'labelAlias';
const DONE_ALIAS = 'doneAlias';
const INPUT_ENTRY = 'entry: entryAlias';
const OUTPUT_ENTRY = 'opened: openedAlias';
const SPREAD_INPUTS = ['spreadA', 'spreadB: spreadBAlias'];
const SPREAD_OUTPUTS = ['moved: movedAlias'];

@Directive({
  selector: '[panel]',
  inputs: [INPUT_ENTRY, ...SPREAD_INPUTS],
  outputs: [OUTPUT_ENTRY, ...SPREAD_OUTPUTS],
})
export class Panel {
  entry = '';
  spreadA = '';
  spreadB = '';
  opened = new EventEmitter<void>();
  moved = new EventEmitter<number>();

  @Input(LABEL_ALIAS) label = '';
  @Input({alias: NAMES.hint, required: true}) hint = '';
  @Output(DONE_ALIAS) done = new EventEmitter<void>();
  @Output(NAMES.closed) closed = new EventEmitter<void>();
}
```
