# /tsconfig.json
```json
{
  "compilerOptions": {
    "strict": true
  },
  "files": ["track_illegal.ts"]
}
```

# /track_illegal.ts
```ts
import { Component } from '@angular/core';

// Local references and `@let` declarations cannot be read from a track function
// (upstream remove_illegal_track_references.ts / remove_illegal_let_references.ts).
@Component({
  selector: 'track-illegal-cmp',
  template: `
    <input #ref />
    @let letVar = 1;
    @for (item of items; track ref.value + letVar) {
      {{ item }}
    }
  `,
})
export class TrackIllegalCmp {
  items: any[] = [];
}
```
