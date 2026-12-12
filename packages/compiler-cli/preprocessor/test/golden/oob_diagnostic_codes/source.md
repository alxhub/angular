# /tsconfig.json
```json
{
  "compilerOptions": {
    "strict": true,
    "skipLibCheck": true,
    "moduleResolution": "node",
    "target": "es2022",
    "lib": ["es2022", "dom"]
  },
  "angularCompilerOptions": {
    "strictTemplates": true
  },
  "files": ["oob_diagnostic_codes.ts"]
}
```

# /oob_diagnostic_codes.ts
```ts
import {Component, Directive, Input} from '@angular/core';

const ɵNgFieldDirective = Symbol();

@Directive({selector: '[formField]'})
export class FormField {
  @Input() formField: any;
  [ɵNgFieldDirective] = true;
}

@Component({selector: 'foo', template: ''})
export class FooA {}

@Component({selector: 'foo', template: ''})
export class FooB {}

@Directive()
export class DuplicateHostDir {
  @Input({alias: 'foo'}) inp: any;
}

@Directive({hostDirectives: [{directive: DuplicateHostDir, inputs: ['foo']}]})
export class HostDir {}

@Directive({
  selector: '[conflictDir]',
  hostDirectives: [HostDir, {directive: DuplicateHostDir, inputs: ['foo: alias']}],
})
export class ConflictDir {}

@Component({
  selector: 'my-app',
  imports: [FormField, FooA, FooB, ConflictDir],
  template: `
    <foo></foo>
    @defer (on hover) {
      <span>Loaded</span>
    } @placeholder {
      <div></div><div></div>
    }
    <input [formField]="field" [value]="text" [attr.max]="limit" min="1">
    <input [formField]="field" [(value)]="text">
    <div conflictDir></div>
  `,
})
export class MyApp {
  field: any;
  text = '';
  limit = 10;
}
```
