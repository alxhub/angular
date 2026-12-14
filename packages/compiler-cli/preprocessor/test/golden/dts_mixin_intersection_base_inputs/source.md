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
  "files": ["app.component.ts"]
}
```

# /node_modules/material-lib/package.json
```json
{
  "name": "material-lib",
  "types": "index.d.ts"
}
```

# /node_modules/material-lib/index.d.ts
```ts
import * as i0 from "@angular/core";

export interface CanColor {
  color: string;
}
export type Constructor<T> = new (...args: any[]) => T;

export declare class MixinBase {
  value: number;
  static ɵdir: i0.ɵɵDirectiveDeclaration<MixinBase, never, never, { value: "value" }, {}, never, never, true, never>;
}

declare const _MatIntersectionBase: Constructor<CanColor> & typeof MixinBase;

export declare class MatIntersection extends _MatIntersectionBase {
  extra: boolean;
  static ɵcmp: i0.ɵɵComponentDeclaration<MatIntersection, "mat-intersection", never, { extra: "extra" }, {}, never, never, true, never>;
}

declare const _MatParenthesizedBase: (typeof MixinBase);

export declare class MatParenthesized extends _MatParenthesizedBase {
  static ɵcmp: i0.ɵɵComponentDeclaration<MatParenthesized, "mat-parenthesized", never, {}, {}, never, never, true, never>;
}

declare const _MatVariableBase: typeof MixinBase;

export declare class MatVariable extends _MatVariableBase {
  static ɵcmp: i0.ɵɵComponentDeclaration<MatVariable, "mat-variable", never, {}, {}, never, never, true, never>;
}
```

# /app.component.ts
```ts
import { Component } from '@angular/core';
import { MatIntersection, MatParenthesized, MatVariable } from 'material-lib';

@Component({
  selector: 'app-root',
  template: `
    <mat-intersection [value]="1" [extra]="true"></mat-intersection>
    <mat-parenthesized [value]="2"></mat-parenthesized>
    <mat-variable [value]="3"></mat-variable>
  `,
  imports: [MatIntersection, MatParenthesized, MatVariable],
})
export class AppComponent {}
```
