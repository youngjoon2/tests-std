use super::*;
use crate::{inspection::*, knowledge::LoadedKnowledge};

impl RunModel {
    fn inspection_connection(&self) -> Result<(), InspectionUnavailable> {
        let connection = self.connection();
        if !self.connected
            || !self.hub.is_alive()
            || !matches!(connection.state, ConnectionState::Connected)
        {
            return Err(InspectionUnavailable::Connection(Box::new(connection)));
        }
        Ok(())
    }

    /// Background only; no connection, save or inspection request is made here.
    pub fn inspection_availability(
        &self,
        target: &InspectionTarget,
    ) -> Result<(), InspectionUnavailable> {
        let source = target.capture()?;
        self.inspection_connection()?;
        self.backend.inspect_availability(&source.value.path)?;
        Ok(())
    }

    /// Send through this model's sole session, then release the model borrow.
    /// The per-document service owns duplicate rejection and result retention.
    pub fn request_inspection(
        &mut self,
        target: &InspectionTarget,
        knowledge: Option<&LoadedKnowledge>,
    ) -> Result<PendingInspection, InspectionUnavailable> {
        let source = target.capture()?;
        self.inspection_connection()?;
        let support = InspectionLocatorSupport::assess(knowledge, self.executable.as_ref());
        let response = self.backend.inspect(source.value.path.clone())?;
        Ok(PendingInspection {
            source,
            support,
            response,
        })
    }
}
