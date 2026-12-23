//! A passive worker: one in-flight read, no self-timer or wake while idle.
//! Only visible Info requests samples. Stale results are never recorded.
use bluebox::{history::Observation, resources::ResourcesCollector};
use rune::Waker;
use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
    mpsc::{Receiver, SyncSender, TryRecvError, TrySendError, sync_channel},
};

pub(super) struct Sampler {
    command: SyncSender<u64>,
    reply: Receiver<(u64, Option<Observation>)>,
    epoch: Arc<AtomicU64>,
    busy: bool,
}

impl Sampler {
    pub fn start(wake: Waker) -> std::io::Result<Self> {
        let mut collector = ResourcesCollector::default();
        Self::with_source(wake, move |reset| {
            if reset {
                collector.reset();
            }
            collector.sample().into()
        })
    }
    pub(super) fn with_source(
        wake: Waker,
        mut sample: impl FnMut(bool) -> Observation + Send + 'static,
    ) -> std::io::Result<Self> {
        let (command, commands) = sync_channel(1);
        let (replies, reply) = sync_channel(1);
        let epoch = Arc::new(AtomicU64::new(0));
        let current = Arc::clone(&epoch);
        std::thread::Builder::new()
            .name("bluebox-resources".into())
            .spawn(move || {
                let mut previous = None;
                while let Ok(request) = commands.recv() {
                    let obs = (request == current.load(Ordering::Acquire)).then(|| {
                        let value = sample(previous != Some(request));
                        previous = Some(request);
                        value
                    });
                    if replies.send((request, obs)).is_err() {
                        break;
                    }
                    // No extra native wake merely to discard a superseded read.
                    if request == current.load(Ordering::Acquire) {
                        wake();
                    }
                }
            })?;
        Ok(Self {
            command,
            reply,
            epoch,
            busy: false,
        })
    }
    pub fn invalidate(&mut self) {
        self.epoch.fetch_add(1, Ordering::AcqRel);
    }
    /// Never queue more work when a sample is already in flight.
    pub fn request(&mut self) -> Result<(), ()> {
        if !self.busy {
            match self.command.try_send(self.epoch.load(Ordering::Acquire)) {
                Ok(()) => self.busy = true,
                Err(TrySendError::Full(_)) => (),
                Err(TrySendError::Disconnected(_)) => return Err(()),
            }
        }
        Ok(())
    }
    pub fn take(&mut self) -> Result<Option<Observation>, ()> {
        match self.reply.try_recv() {
            Ok((epoch, value)) => {
                self.busy = false;
                Ok(value.filter(|_| epoch == self.epoch.load(Ordering::Acquire)))
            }
            Err(TryRecvError::Empty) => Ok(None),
            Err(TryRecvError::Disconnected) => Err(()),
        }
    }
}

impl Drop for Sampler {
    fn drop(&mut self) {
        // Dropping the channels also wakes an idle worker. A read already in
        // flight may finish, but cannot update a newly opened application.
        self.invalidate();
    }
}
