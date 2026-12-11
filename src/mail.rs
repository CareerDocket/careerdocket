use laravel::mail::Mailable;

/// Tells a user a reminder is due. It names only the reminder's title, never notes or employer
/// correspondence, since email passes through third parties...
#[derive(Mailable)]
#[mail(subject = "CareerDocket reminder: {title}")]
pub struct ReminderDue {
    pub name: String,
    pub title: String,
}
