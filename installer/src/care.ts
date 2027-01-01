// One request to the Engine at a time for one part of a screen: whether it runs and why it did not work.
import { ref } from 'vue';
import { asProblem } from './flow.ts';
import type { Problem } from './types.ts';

export function useRequest() {
  const pending = ref(false);
  const problem = ref<Problem | null>(null);
  // Runs `work`; answers whether it worked.
  async function run(work: () => Promise<unknown>): Promise<boolean> {
    pending.value = true;
    problem.value = null;
    try {
      await work();
      return true;
    } catch (error) {
      problem.value = asProblem(error);
      return false;
    } finally {
      pending.value = false;
    }
  }
  return { pending, problem, run };
}
