# /out/panel.ts
```ts
import { Directive, EventEmitter, Input, Output } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

// Constants declared in the same file resolve in local compilation mode too.
const NAMES = { hint: 'hintAlias', closed: 'closedAlias' } as const;
const LABEL_ALIAS = 'labelAlias';
const DONE_ALIAS = 'doneAlias';
const INPUT_ENTRY = 'entry: entryAlias';
const OUTPUT_ENTRY = 'opened: openedAlias';
const SPREAD_INPUTS = ['spreadA', 'spreadB: spreadBAlias'];
const SPREAD_OUTPUTS = ['moved: movedAlias'];

export class Panel {
  entry = '';
  spreadA = '';
  spreadB = '';
  opened = new EventEmitter<void>();
  moved = new EventEmitter<number>();

  label = '';
  hint = '';
  done = new EventEmitter<void>();
  closed = new EventEmitter<void>();
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<Panel, never> = function Panel_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || Panel)();
  };
  // @ts-ignore
  static ɵdir: i0.ɵɵDirectiveDeclaration<
    Panel,
    '[panel]',
    never,
    {
      'entry': { 'alias': 'entryAlias'; 'required': false };
      'spreadA': { 'alias': 'spreadA'; 'required': false };
      'spreadB': { 'alias': 'spreadBAlias'; 'required': false };
      'label': { 'alias': 'labelAlias'; 'required': false };
      'hint': { 'alias': 'hintAlias'; 'required': true };
    },
    {
      'opened': 'openedAlias';
      'moved': 'movedAlias';
      'done': 'doneAlias';
      'closed': 'closedAlias';
    },
    never,
    never,
    true,
    never
  > =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineDirective({
      type: Panel,
      selectors: [['', 'panel', '']],
      inputs: {
        entry: [0, 'entryAlias', 'entry'],
        spreadA: 'spreadA',
        spreadB: [0, 'spreadBAlias', 'spreadB'],
        label: [0, 'labelAlias', 'label'],
        hint: [0, 'hintAlias', 'hint'],
      },
      outputs: {
        opened: 'openedAlias',
        moved: 'movedAlias',
        done: 'doneAlias',
        closed: 'closedAlias',
      },
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        Panel,
        [
          {
            type: Directive,
            args: [
              {
                selector: '[panel]',
                inputs: [INPUT_ENTRY, ...SPREAD_INPUTS],
                outputs: [OUTPUT_ENTRY, ...SPREAD_OUTPUTS],
              },
            ],
          },
        ],
        null,
        {
          label: [{ type: Input, args: [LABEL_ALIAS] }],
          hint: [{ type: Input, args: [{ alias: NAMES.hint, required: true }] }],
          done: [{ type: Output, args: [DONE_ALIAS] }],
          closed: [{ type: Output, args: [NAMES.closed] }],
        },
      );
  }
}

```