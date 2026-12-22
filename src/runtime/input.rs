// A runtime belongs to one execution or worker. Avoid generating a
// thread-local initializer and destructor just to hold a reusable line.
type InputBuffer = Cell<String>;

impl Runtime {
    fn read_line(mut s: String) -> String {
        s.clear();
        if io_or_fail(io::stdin().read_line(&mut s)) == 0 {
            fail("unexpected end of input");
        }
        if s.ends_with('\n') {
            s.pop();
            if s.ends_with('\r') {
                s.pop();
            }
        }
        s
    }

    fn input(&self) -> String {
        let read = || Self::read_line(String::new());
        if matches!(*self.trace.borrow(), Trace::Live) {
            read()
        } else {
            let value = self.event("in", read);
            self.completed();
            value
        }
    }

    // A borrowed call cannot retain the input slice. Take the allocation
    // out of the slot before invoking user code so nested reads work too.
    fn with_input<T>(&self, use_line: impl FnOnce(&str) -> T) -> T {
        if !matches!(*self.trace.borrow(), Trace::Live) {
            return use_line(&self.input());
        }
        let line = Self::read_line(self.input_buffer.take());
        let result = use_line(&line);
        if line.capacity() <= 16 * 1024 {
            self.input_buffer.set(line);
        }
        result
    }
}
