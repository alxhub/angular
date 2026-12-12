# /tsconfig.json

```json
{
  "compilerOptions": {
    "strict": true
  },
  "files": ["panel.ts", "app.ts"]
}
```

# /names.ts

```ts
// Aliases and metadata entries that live in another file than the directive using them.
export const NAMES = {
  hint: 'hintAlias',
  closed: 'closedAlias',
} as const;
export const IMPORTED_INPUT_ALIAS = 'importedAlias';
export const IMPORTED_OUTPUT_ALIAS = 'importedChange';
export const INPUT_ENTRY = 'entry: entryAlias';
export const OUTPUT_ENTRY = 'opened: openedAlias';
export const SPREAD_INPUTS = ['spreadA', 'spreadB: spreadBAlias'];
export const SPREAD_OUTPUTS = ['moved: movedAlias'];
```

# /panel.ts

```ts
import {Directive, EventEmitter, Input, Output} from '@angular/core';
import {
  IMPORTED_INPUT_ALIAS,
  IMPORTED_OUTPUT_ALIAS,
  INPUT_ENTRY,
  NAMES,
  OUTPUT_ENTRY,
  SPREAD_INPUTS,
  SPREAD_OUTPUTS,
} from './names';

const LABEL_ALIAS = 'labelAlias';
const DONE_ALIAS = 'doneAlias';
const LOCAL_INPUT_ENTRY = 'local: localAlias';

@Directive({
  selector: '[panel]',
  // Metadata array entries held in constants: imported and local entries, and spreads.
  inputs: [INPUT_ENTRY, LOCAL_INPUT_ENTRY, ...SPREAD_INPUTS],
  outputs: [OUTPUT_ENTRY, ...SPREAD_OUTPUTS],
})
export class Panel {
  entry = '';
  local = '';
  spreadA = '';
  spreadB = '';
  opened = new EventEmitter<void>();
  moved = new EventEmitter<number>();

  // `@Input(CONST)` with a constant from this file.
  @Input(LABEL_ALIAS) label = '';
  // `@Input({alias: NAMES.x})` reading a property of an imported object constant.
  @Input({alias: NAMES.hint}) hint = '';
  // An alias imported from another file.
  @Input(IMPORTED_INPUT_ALIAS) imported = '';

  @Output(DONE_ALIAS) done = new EventEmitter<void>();
  @Output(NAMES.closed) closed = new EventEmitter<void>();
  @Output(IMPORTED_OUTPUT_ALIAS) importedChange = new EventEmitter<string>();
}
```

# /app.ts

```ts
import {Component} from '@angular/core';
import {Panel} from './panel';

@Component({
  selector: 'app-root',
  template: `
    <div
      panel
      [entryAlias]="text"
      [localAlias]="text"
      [spreadA]="text"
      [spreadBAlias]="text"
      [labelAlias]="text"
      [hintAlias]="text"
      [importedAlias]="text"
      (openedAlias)="onEvent()"
      (movedAlias)="onEvent()"
      (doneAlias)="onEvent()"
      (closedAlias)="onEvent()"
      (importedChange)="onEvent()"
    ></div>
  `,
  imports: [Panel],
})
export class App {
  text = 'x';
  onEvent() {}
}
```
