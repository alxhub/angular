# /tsconfig.json

```json
{
  "compilerOptions": {
    "strict": true
  },
  "files": ["app.ts"]
}
```

# /app.ts

```ts
import {Component} from '@angular/core';

// NG2027: legacy `animations` together with `animate.enter`; the component is not compiled.
@Component({
  selector: 'conflict',
  animations: [],
  template: '@if (show) { <div><p animate.enter="fade"></p></div> }',
})
export class Conflict {
  show = true;
}

// NG2027: a bound `[animate.leave]` counts as well.
@Component({
  selector: 'bound-conflict',
  animations: [],
  template: '<span [animate.leave]="cls"></span>',
})
export class BoundConflict {
  cls = 'out';
}

// No error: legacy animations alone.
@Component({
  selector: 'legacy',
  animations: [],
  template: '<div [@fade]="state"></div>',
})
export class Legacy {
  state = 'in';
}

// No error: `animate.enter` alone.
@Component({
  selector: 'modern',
  template: '<div animate.enter="fade"></div>',
})
export class Modern {}
```
